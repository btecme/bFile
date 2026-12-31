#requires -Version 7.4
# bFile: upstream v1.3.4 x64 release payload, no Velopack, signing or publication.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Push-Location $PSScriptRoot
try {
    if (git status --porcelain) { throw 'Build from a clean checkout' }
    $rev = git rev-parse HEAD
    $brand = Get-Content portable/identity.txt -Raw | ConvertFrom-StringData
    $name = $brand.NAME
    $target = 'x86_64-pc-windows-msvc'
    python -B portable/test_stage.py
    python -B portable/test_candidate.py
    python -B portable/window_icons.py
    New-Item -ItemType Directory -Force "$PSScriptRoot/target" | Out-Null
    rustc --edition=2024 --test portable/../vendor/gpui/src/bfile_clipboard_hash.rs -o "$PSScriptRoot/target/bfile-clipboard-hash-tests.exe"
    & "$PSScriptRoot/target/bfile-clipboard-hash-tests.exe"
    python portable/check_cloud.py
    $src = python portable/stage.py
    $env:CARGO_TARGET_DIR = "$PSScriptRoot/target/cargo"
    $out = "$PSScriptRoot/target/dist"
    $stage = "$src/bundle"
    $bin = "$env:CARGO_TARGET_DIR/$target/release"
    $packages = @('-p','rf-app','-p','rf-dialog','-p','rf-shellguard','-p','rf-elevate','-p','rf-launcher')
    $env:CARGO_PROFILE_TEST_DEBUG = '0'
    Push-Location $src
    try {
        cargo test --locked --target $target -p rf-core -p rf-i18n -p rf-settings --lib
        cargo test --locked --target $target -p rf-i18n --test english_only
        cargo test --locked --target $target -p rf-win --lib -- fastrecycle::tests::strict_ an_event_name_that_is_in_use_is_refused_not_shared bfile_safety fastcopy::tests::moves_on_one_volume_rename_and_merge fileops::tests::without_a_shell_a_permanent_delete portable::tests --test-threads=1
        cargo test --locked --target $target -p rf-app --lib -- commander_recycle_stays_strict workspace::commander:: branding::tests:: bfile_caption_keeps_tabs bfile_agenda_time bfile_exclusion_tests upstream_promotions_and_self_updates_stay_disabled saved_shortcuts_keep_their_action_names brand::tests --test-threads=1
        cargo test --locked --target $target -p gpui_platform_windows --lib clipboard::tests -- --test-threads=1
        if ($env:GITHUB_ACTIONS -eq 'true' -and $env:RUNNER_ENVIRONMENT -eq 'github-hosted') {
            $env:GPUI_TEST_RUNNER = 'github-hosted'
            cargo test --locked --target $target -p gpui_platform_windows --lib clipboard::tests::isolated_clipboard_round_trips -- --ignored --exact --test-threads=1
        }
        cargo build --locked --release --target $target @packages
        New-Item -ItemType Directory -Force "$stage/current",$out | Out-Null
        $map = [ordered]@{
            'rustyfiles-launcher.exe' = "$name.exe"
            'rustyfiles.exe' = "current/$name.exe"
            'directlook.exe' = "current/$($brand.LOOK).exe"
            'rustyfiles-elevated.exe' = "current/$name-elevated.exe"
            'rustyfiles-shellguard.exe' = "current/$name-shellguard.exe"
            'rustyfiles_dialog.dll' = "current/$($name)_dialog.dll"
        }
        $hashes = [ordered]@{}
        foreach ($entry in $map.GetEnumerator()) {
            $dest = "$stage/$($entry.Value)"
            Copy-Item "$bin/$($entry.Key)" $dest
            $version = (Get-Item $dest).VersionInfo
            if ($version.ProductName -cne $name -or $version.CompanyName -cne $brand.PUBLISHER) { throw "Wrong identity: $dest" }
            $hashes[$entry.Value] = (Get-FileHash $dest).Hash
        }
        New-Item -ItemType File "$stage/.portable" | Out-Null
        Copy-Item LICENSE,THIRD-PARTY-NOTICES.md,README.md "$stage/"
        Copy-Item LICENSE "$stage/current/"
        New-Item -ItemType Directory -Force "$stage/docs","$stage/crates/rf-ui/assets/icons","$stage/crates/rf-win/src" | Out-Null
        Copy-Item "$PSScriptRoot/docs/UPSTREAM.md","$PSScriptRoot/docs/CLOUD-TEST-PLAN.md","$PSScriptRoot/docs/BFILE-AUDIT.md","$PSScriptRoot/docs/ASSET-RIGHTS.md","$PSScriptRoot/docs/DEPENDENCY-RIGHTS.md" "$stage/docs/"
        New-Item -ItemType Directory -Force "$stage/portable" | Out-Null
        Copy-Item "$PSScriptRoot/portable/$($brand.PNG)" "$stage/portable/"
        # Preserve README-relative paths and the exact test sources from this checkout.
        Copy-Item "$PSScriptRoot/docs/DECISIONS.md" "$stage/docs/"
        Copy-Item "$PSScriptRoot/crates/rf-win/src/bfile_fastcopy_tests.rs","$PSScriptRoot/crates/rf-win/src/bfile_fileops_tests.rs" "$stage/crates/rf-win/src/"
        Copy-Item crates/rf-ui/assets/icons/LICENSE-LUCIDE "$stage/crates/rf-ui/assets/icons/"
        Copy-Item crates/rf-app/assets/fonts/*OFL.txt,crates/rf-app/assets/emoji/unicode-license.txt "$stage/"
        Copy-Item crates/rf-app/assets/fonts/InalSans-README.txt "$stage/"
        Copy-Item "$PSScriptRoot/vendor/gpui/VENDORED.md" "$stage/docs/GPUI-VENDORED.md"
        Copy-Item "$PSScriptRoot/vendor/gpui_platform_windows/VENDORED.md" "$stage/docs/GPUI-WINDOWS-VENDORED.md"
        Copy-Item "$PSScriptRoot/docs/WINDOWS-CANDIDATE-CHECKLIST.md" "$stage/docs/"
        Copy-Item "$PSScriptRoot/vendor/gpui/LICENSE-APACHE" "$stage/GPUI-APACHE.txt"
        python "$PSScriptRoot/portable/notices.py" "$stage/DEPENDENCIES.txt"
        $record = [ordered]@{product=$name; publisher=$brand.PUBLISHER; commit=$rev; upstream=(Get-Content "$PSScriptRoot/portable/base.txt" -Raw).Trim(); target=$target; rustc=(rustc -V); cargo=(cargo -V); timeUtc=[DateTime]::UtcNow.ToString('o'); lockSha256=(Get-FileHash Cargo.lock).Hash; binaries=$hashes; tests='selected noninteractive gates only'; signed=$false}
        $record | ConvertTo-Json -Depth 4 | Set-Content "$stage/build.json"
        Copy-Item "$stage/build.json",branding.json $out
        $zip = "$name-x64-portable.zip"
        $tmp = "$src/$zip"
        [IO.Compression.ZipFile]::CreateFromDirectory($stage, $tmp)
        $z = [IO.Compression.ZipFile]::OpenRead($tmp)
        try {
            $entries = $z.Entries.FullName
            foreach ($file in @($map.Values) + @('.portable','build.json','LICENSE','DEPENDENCIES.txt','THIRD-PARTY-NOTICES.md',
                'README.md',"portable/$($brand.PNG)",'docs/BFILE-AUDIT.md','docs/DECISIONS.md',
                'crates/rf-win/src/bfile_fastcopy_tests.rs','crates/rf-win/src/bfile_fileops_tests.rs',
                'GPUI-APACHE.txt','docs/GPUI-VENDORED.md','docs/GPUI-WINDOWS-VENDORED.md','docs/WINDOWS-CANDIDATE-CHECKLIST.md','InalSans-OFL.txt','JetBrainsMono-OFL.txt','OFL.txt','InalSans-README.txt','unicode-license.txt',
                'crates/rf-ui/assets/icons/LICENSE-LUCIDE','docs/ASSET-RIGHTS.md','docs/DEPENDENCY-RIGHTS.md')) {
                if ($entries -cnotcontains $file) { throw "Missing: $file" }
            }
            if ($entries -match '(?i)(^|/)(Update|rclone|rustyfiles|directlook)\.exe$') { throw 'Unexpected binary' }
            if ($entries -match '(?i)(^|/)assets/fonts/(lilex|ibm-plex-sans)/') { throw 'Test font fixtures must not enter the runtime bundle' }
        } finally { $z.Dispose() }
        Copy-Item $tmp "$out/$zip" -Force
        "$((Get-FileHash $tmp).Hash)  $zip" | Set-Content "$out/$zip.sha256" -Encoding ascii
    } finally { Pop-Location }
} finally { Pop-Location }

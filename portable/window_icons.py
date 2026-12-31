"""Original bFile window controls, drawn from simple geometry; root MIT terms."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
HEADER = '<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24">\n'
DRAWINGS = {
    "close": '<path d="M7 7 17 17M17 7 7 17" fill="none" stroke="#000" stroke-width="1.6" stroke-linecap="square"/>',
    "maximize": '<rect x="6" y="6" width="12" height="12" fill="none" stroke="#000" stroke-width="1.6"/>',
    "minimize": '<path d="M6 13H18" fill="none" stroke="#000" stroke-width="1.6" stroke-linecap="square"/>',
    "restore": '<path d="M9 9V5H19V15H15" fill="none" stroke="#000" stroke-width="1.6"/><rect x="5" y="9" width="10" height="10" fill="none" stroke="#000" stroke-width="1.6"/>',
}


def icons():
    return {f"window-{name}.svg": HEADER + "  " + drawing + "\n</svg>\n" for name, drawing in DRAWINGS.items()}


if __name__ == "__main__":
    for name, svg in icons().items():
        dest = ROOT / "crates/rf-ui/assets/icons" / name
        if sys.argv[1:] == ["--write"]:
            dest.write_text(svg, encoding="utf8")
        elif dest.read_text(encoding="utf8") != svg:
            raise SystemExit("Icon differs from original geometry: " + name)
    print("Four original window controls verified")

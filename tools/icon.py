"""Makes ui/icon.png and assets/icon.ico from assets/icon.svg with a headless Chrome: python3 tools/icon.py CHROME"""
import pathlib, struct, subprocess, sys, tempfile
root = pathlib.Path(__file__).resolve().parent.parent
svg = (root / "assets/icon.svg").read_text()
shots = []
with tempfile.TemporaryDirectory() as d:
    for n in (16, 24, 32, 48, 64, 128, 256):
        page = pathlib.Path(d, "p.html"); png = pathlib.Path(d, f"{n}.png")
        page.write_text(f"<style>*{{margin:0}}svg{{display:block;width:{n}px;height:{n}px}}</style>{svg}")
        subprocess.run([sys.argv[1], "--no-sandbox", "--default-background-color=00000000", f"--window-size={n},{n}", f"--screenshot={png}", page.as_uri()], check=True, capture_output=True)
        shots.append((n, png.read_bytes()))
at, head, body = 6 + 16 * len(shots), struct.pack("<HHH", 0, 1, len(shots)), b""
for n, b in shots:
    head += struct.pack("<BBBBHHII", n % 256, n % 256, 0, 0, 1, 32, len(b), at + len(body)); body += b
(root / "assets/icon.ico").write_bytes(head + body)
(root / "ui/icon.png").write_bytes(dict(shots)[128])

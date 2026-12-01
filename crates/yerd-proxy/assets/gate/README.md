# Gate page assets

Styles and fonts for the site-process gate pages (starting, failed,
unavailable) built in `src/pure/warmup.rs`. Everything is inlined into the
page, so it renders with no network access, including over LAN and tunnels.

- `gate.css`: the page stylesheet. Its colour tokens mirror
  `apps/yerd-gui/src/style.css`; keep them in step when the GUI palette changes.
- `fonts/*.woff2.b64`: base64 WOFF2 subsets of the GUI's bundled faces in
  `apps/yerd-gui/src/assets/fonts`. Inter and JetBrains Mono are under the SIL
  Open Font License (licences alongside). Outage Cut is subset to the four
  glyphs of the "YERD" wordmark.

Regenerate with fontTools (`pip install fonttools brotli`), from the repo root:

```sh
F=apps/yerd-gui/src/assets/fonts
pyftsubset $F/inter/InterVariable.woff2 --unicodes="U+0020-007E,U+00B7,U+2014,U+2019,U+2026" \
  --layout-features=kern --flavor=woff2 --output-file=inter.woff2
pyftsubset $F/jetbrains-mono/JetBrainsMono-Regular.woff2 --unicodes="U+0020-007E" \
  --layout-features= --flavor=woff2 --output-file=jetbrains-mono.woff2
pyftsubset $F/OutageCut.ttf --text=YERD --flavor=woff2 --output-file=outage-cut.woff2
for f in inter jetbrains-mono outage-cut; do
  base64 -i $f.woff2 | tr -d '\n' > crates/yerd-proxy/assets/gate/fonts/$f.woff2.b64
done
```

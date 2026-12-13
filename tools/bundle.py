import base64, pathlib,shutil
P=pathlib.Path
out=P('dist')
out.mkdir(exist_ok=True)
wasm=P('target/wasm32-unknown-unknown/release/hand_motion.wasm')
shutil.copy(wasm,out)
(out/'hand-motion.html').write_text(P('tools/viewer.html').read_text().replace('WASM_HERE',base64.b64encode(wasm.read_bytes()).decode('ascii')))

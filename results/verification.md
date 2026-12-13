# Hand Motion 0.5.0 の検証

2026-12-13。0.4.0の基準コミットは4ff7d6e。開発時点のaude-skills正式版はv0.17.1。実写のコマ番号と対応時刻は[観察記録](../docs/reference-v5.md)を参照。前腕や内部構造の以前の検証は[0.4.0](verification-v4.md)に保存。

## 標準ペン、標準右手

- 100 Hzで176コマ。0.22〜0.54秒に力とトルクから一周を計算。キャッチの成立後は指先とペンの運動を拘束し、親指の接点を軸方向に36.4 mm移動。中指、人差し指の順に荷重を抜く。回転区間の前後は演技上の拘束で運動を与えている。キャッチ直後と終端を一つの姿勢に固定しない。
- 細分化とシワ変位後の各指の頂点から、半径5 mmの円柱側面への最短符号付き距離。荷重のある指で−0.347〜+0.064 mm。薬指と小指の最小値は+2.922 mm、+4.404 mm。無荷重の人差し指と中指で+0.250 mm以上。負値は接触部が軸に食い込む。tools/fine_gap.pyで、各制御面を重みの最大の指に割り当て、両端のテーパーを除外した近似。接触点の物理的正確さを保証しない。
- 従来のBlender経路も別途照合した。シワなしの細分化後の面と力の作用点の最大距離は親指0.516 mm、人差し指0.409 mm、中指0.128 mm以内。爪と金属帯を含むペンのメッシュ交差は176コマで0。こちらは別オブジェクトの爪を使用。
- 透過素材は100 fps、1.76秒の黒い影。比較動画は時間を合わせた別映像。AEでの読み込みや実写との一致は未検証。

## 形状

- 2回細分化した67,554頂点・135,104三角形。ペン回し176コマと、開く・曲げる・一本・二本・戻す121コマで、共通頂点のない三角形同士をBlenderのBVHで照合。交差が検出されたコマは各0。連続時間の衝突検査や任意の手動姿勢、内部の骨同士は対象外。シワの接写では細分化を3回に増やした。3回版の全面交差は未検証。
- 中指の掌側PIP付近で、シワの動的成分を有効化した際の頂点変位の最大値は開いた状態で0.0143 mm、曲げた状態（0.85秒）で0.4927 mm。テスト flexion_changes_actual_fold_geometry で確認。固定の溝と爪は残る。筋膜や皮膚を多層の物質として解くシミュレーションは行っていない。
- 16件のRustテスト、rustfmt、Clippy（ネイティブとWASM）、Nodeで細分化済み297コマの座標差0 mmを確認。Chromiumで演技4種、無地、影、接触、骨と筋腱、透過PNG保存を試験。Blender 4.3.2 で無地のファイルを再度開き、全176コマで頂点差0.000306 mm以内、ペン位置差0.001 mm以内を確認。
- turn.csv は実際の軸の幾何中心と単位方向。turn-trace.csv の角度2列は積分区間に限った値で区間外は端点を保持。握り直し時の向きは turn.csv を使用。turn-loads は指への反力と各関節中心でのモーメント。turn-fine-gap は細分化・シワ変位後の検査結果。

## 再現

READMEのビルドと無地版生成手順、続いて以下を実行。従来版検査では先にREADMEのシーン保存手順も実行する。

```sh
cargo test --locked --release --offline
cargo fmt --check
cargo clippy --locked --offline --all-targets -- -D warnings
cargo clippy --locked --offline --target wasm32-unknown-unknown -- -D warnings
python tools/verify_turn.py results/turn
blender -b --python-exit-code 1 -P tools/clearance.py -- output/turn
blender -b output/scene/turn.blend --python-exit-code 1 -P tools/check_contacts.py -- output/turn
python tools/verify_turn.py output/turn
```

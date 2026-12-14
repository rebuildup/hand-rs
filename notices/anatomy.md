# Hand Motion 0.4 • Right upper limb

BodyParts3D, © Database Center for Life Science (DBCLS), licensed CC-BY-SA 2.1 Japan.
https://creativecommons.org/licenses/by-sa/2.1/jp/
https://lifesciencedb.jp/bp3d/
Source of 4.3 OBJ files and attribution terms https://github.com/olivercase/body_parts_3d_api/tree/fd527e6f4daf732fd814314d9257df5877b844bc

The adapted anatomy data, anatomical Blender scene and visualizations of the
adapted anatomy are distributed under the same CC BY-SA 2.1 Japan terms.
The source object IDs, English names and SHA-256 hashes are listed in assets/atlas.csv.
The coordinate frames, sizes, joint bindings, tissue cross sections, labels,
colors and animation have been adapted for this right-hand study. FJ1469M
uses the mirrored placement. Segmentation reflects source objects; one object
may span a group of muscles or represent a component. The tendon color is an
approximation based on position, not a separate tissue segmentation. This is
an animation model, not a clinical reference.

External skin adapted from Blender Studio / community contributors, Human Base
Meshes 1.4.1, CC0. See notices/mesh.md.

## Blender

01 は骨、02 は前腕、03 は手内筋、04 は皮膚と爪。標準では内部を表示します。
04 のモニターとカメラのアイコンを両方有効にすると皮膚を表示できます。
各部品は1〜144フレーム、24 fpsのシェイプキーを共有します。個々の筋を選択し、
テンキーの / で隔離できます。形状はサンプル間を補間します。動作変更は
Rustで再計算してください。各部位のメッシュを操作するリグは含みません。

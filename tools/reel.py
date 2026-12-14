"""Join the seven clean clips with Japanese chapter labels."""
from pathlib import Path
import subprocess
import sys

titles = [
    ("typing", "両手のタイピング"),
    ("writing", "筆記とペンの持ち上げ"),
    ("phone", "地図の拡大とスクロール"),
    ("piano", "分散和音と和音"),
    ("pads", "ドラムパッドの連打"),
    ("mixer", "フェーダーの同時操作"),
    ("wave", "指のウェーブ"),
]
dest = Path(sys.argv[1])
args = ["ffmpeg", "-y", "-v", "error", "-filter_complex_threads", "3"]
filters = []
for i, (stem, title) in enumerate(titles):
    args += ["-threads", "2", "-i", str(dest / (stem + "-v9.mp4"))]
    filters.append(
        f"[{i}:v]scale=1152:720,fps=40,setsar=1,"
        f"drawbox=x=26:y=650:w={133+len(title)*23}:h=46:color=0x14191f@0.89:t=fill,"
        "drawtext=fontfile=/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf:"
        f"text='0{i+1} / 07':fontcolor=0xffae70:fontsize=20:x=42:y=665,"
        "drawtext=fontfile=/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc:"
        f"text='{title}':fontcolor=0xfaf8f4:fontsize=22:x=145:y=661[v{i}]"
    )
filters.append("".join(f"[v{i}]" for i in range(len(titles))) + "concat=n=7:v=1:a=0[out]")
args += [
    "-filter_complex", ";".join(filters), "-map", "[out]", "-an", "-c:v", "libx264",
    "-crf", "15", "-threads", "4", "-pix_fmt", "yuv420p", "-movflags", "+faststart",
    str(dest / "hand-studies-v9.mp4"),
]
subprocess.run(args, check=True)

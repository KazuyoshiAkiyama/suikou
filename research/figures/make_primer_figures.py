"""解説用の図を draw.io で開ける SVG として書き出す。

使い方: python make_primer_figures.py <出力ディレクトリ>

同じ指定から SVG と mxfile の両方を組み立てる。片方だけを手で直すと、
draw.io で開いた図と画面に出る図が食い違う。1つの指定から両方を出す。

出力は `<名前>.drawio.svg` である。SVG の `content` 属性に mxfile を埋める。
draw.io はこの属性を読んで編集できる状態で開く。
"""

import html
import pathlib
import sys

FONT = "'Hiragino Sans','Noto Sans JP','Yu Gothic',sans-serif"
PALETTE = {
    "layer": ("#eef2ff", "#4f46e5"),
    "data": ("#f0fdf4", "#15803d"),
    "stop": ("#fef2f2", "#b91c1c"),
    "plain": ("#f8fafc", "#64748b"),
    "note": ("#fffbeb", "#b45309"),
}
LINE = 19  # 行送り


class Figure:
    def __init__(self, name, width, height, title):
        self.name = name
        self.width = width
        self.height = height
        self.title = title
        self.nodes = []
        self.edges = []
        self.labels = []

    def box(self, nid, x, y, w, h, lines, kind="plain", bold_first=True):
        self.nodes.append((nid, x, y, w, h, lines, kind, bold_first))

    def edge(self, src, dst, label="", dashed=False):
        self.edges.append((src, dst, label, dashed))

    def text(self, x, y, lines, size=13, anchor="start", color="#334155"):
        self.labels.append((x, y, lines, size, anchor, color))

    def _node(self, nid):
        for n in self.nodes:
            if n[0] == nid:
                return n
        raise KeyError(nid)

    def _anchor(self, src, dst):
        """箱の中心を結ぶ線が辺と交わる点を返す。縦横のどちらかに寄せる。"""
        _, sx, sy, sw, sh, *_ = self._node(src)
        _, dx, dy, dw, dh, *_ = self._node(dst)
        scx, scy = sx + sw / 2, sy + sh / 2
        dcx, dcy = dx + dw / 2, dy + dh / 2
        if abs(dcy - scy) >= abs(dcx - scx):
            if dcy > scy:
                return (scx, sy + sh), (dcx, dy)
            return (scx, sy), (dcx, dy + dh)
        if dcx > scx:
            return (sx + sw, scy), (dx, dcy)
        return (sx, scy), (dx + dw, dcy)

    def svg(self):
        out = [
            '<?xml version="1.0" encoding="UTF-8"?>',
            f'<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
            f'width="{self.width}" height="{self.height}" '
            f'viewBox="0 0 {self.width} {self.height}" '
            f'role="img" aria-label="{html.escape(self.title)}" '
            f'content="{html.escape(self.mxfile(), quote=True)}">',
            f"<title>{html.escape(self.title)}</title>",
            '<defs><marker id="a" markerWidth="10" markerHeight="8" refX="9" refY="4" '
            'orient="auto"><path d="M0,0 L10,4 L0,8 z" fill="#475569"/></marker></defs>',
            f'<rect width="{self.width}" height="{self.height}" fill="#ffffff"/>',
        ]
        for src, dst, label, dashed in self.edges:
            (x1, y1), (x2, y2) = self._anchor(src, dst)
            dash = ' stroke-dasharray="6 4"' if dashed else ""
            out.append(
                f'<line x1="{x1:.0f}" y1="{y1:.0f}" x2="{x2:.0f}" y2="{y2:.0f}" '
                f'stroke="#475569" stroke-width="1.6" marker-end="url(#a)"{dash}/>'
            )
            if label:
                mx, my = (x1 + x2) / 2, (y1 + y2) / 2
                out.append(
                    f'<rect x="{mx - len(label) * 6.6 / 2 - 4:.0f}" y="{my - 11:.0f}" '
                    f'width="{len(label) * 6.6 + 8:.0f}" height="18" rx="3" fill="#ffffff"/>'
                    f'<text x="{mx:.0f}" y="{my + 3:.0f}" text-anchor="middle" '
                    f'font-family="{FONT}" font-size="12" fill="#475569">{html.escape(label)}</text>'
                )
        for nid, x, y, w, h, lines, kind, bold_first in self.nodes:
            fill, stroke = PALETTE[kind]
            out.append(
                f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="7" fill="{fill}" '
                f'stroke="{stroke}" stroke-width="1.6"/>'
            )
            top = y + h / 2 - (len(lines) - 1) * LINE / 2 + 5
            for i, line in enumerate(lines):
                weight = "600" if i == 0 and bold_first else "400"
                size = 14 if i == 0 and bold_first else 12.5
                color = "#0f172a" if i == 0 and bold_first else "#475569"
                out.append(
                    f'<text x="{x + w / 2}" y="{top + i * LINE:.0f}" text-anchor="middle" '
                    f'font-family="{FONT}" font-size="{size}" font-weight="{weight}" '
                    f'fill="{color}">{html.escape(line)}</text>'
                )
        for x, y, lines, size, anchor, color in self.labels:
            for i, line in enumerate(lines):
                out.append(
                    f'<text x="{x}" y="{y + i * LINE}" text-anchor="{anchor}" '
                    f'font-family="{FONT}" font-size="{size}" fill="{color}">'
                    f"{html.escape(line)}</text>"
                )
        out.append("</svg>")
        return "\n".join(out)

    def mxfile(self):
        cells = [
            '<mxCell id="0"/>',
            '<mxCell id="1" parent="0"/>',
        ]
        for nid, x, y, w, h, lines, kind, _ in self.nodes:
            fill, stroke = PALETTE[kind]
            label = html.escape("\n".join(lines)).replace("\n", "&#10;")
            style = (
                f"rounded=1;whiteSpace=wrap;html=1;fillColor={fill};"
                f"strokeColor={stroke};fontSize=13;align=center;verticalAlign=middle"
            )
            cells.append(
                f'<mxCell id="{nid}" value="{label}" style="{style}" vertex="1" parent="1">'
                f'<mxGeometry x="{x}" y="{y}" width="{w}" height="{h}" as="geometry"/></mxCell>'
            )
        for i, (src, dst, label, dashed) in enumerate(self.edges):
            style = "edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;strokeColor=#475569"
            if dashed:
                style += ";dashed=1"
            cells.append(
                f'<mxCell id="e{i}" value="{html.escape(label)}" style="{style}" '
                f'edge="1" parent="1" source="{src}" target="{dst}">'
                f'<mxGeometry relative="1" as="geometry"/></mxCell>'
            )
        for i, (x, y, lines, size, _, _) in enumerate(self.labels):
            label = html.escape("\n".join(lines)).replace("\n", "&#10;")
            cells.append(
                f'<mxCell id="t{i}" value="{label}" style="text;html=1;align=left;'
                f'verticalAlign=top;fontSize={int(size)}" vertex="1" parent="1">'
                f'<mxGeometry x="{x}" y="{y - 14}" width="420" height="{len(lines) * 20}" '
                f'as="geometry"/></mxCell>'
            )
        body = "".join(cells)
        return (
            '<mxfile host="suikou"><diagram name="'
            + html.escape(self.title)
            + '"><mxGraphModel dx="800" dy="600" grid="0" page="0">'
            f"<root>{body}</root></mxGraphModel></diagram></mxfile>"
        )


def write(fig, out_dir):
    path = pathlib.Path(out_dir) / f"{fig.name}.drawio.svg"
    path.write_text(fig.svg() + "\n", encoding="utf-8")
    print(path)


def fig_layers():
    f = Figure("layers", 820, 430, "三層の構え")
    f.box("skill", 60, 60, 220, 92,
          ["SKILL.md", "指針を読ませる", "要求の強さ: 任意"], "layer")
    f.box("hook", 300, 60, 220, 92,
          ["hooks", "意図と構造を確かめる", "要求の強さ: 推奨"], "layer")
    f.box("check", 540, 60, 220, 92,
          ["check", "合格と不合格を判定する", "要求の強さ: 必須"], "layer")
    f.box("soft", 60, 230, 220, 108,
          ["判断を要する要求", "語の選び方", "段落の意図", "文の関係"], "data")
    f.box("mid", 300, 230, 220, 108,
          ["位置は決まるが", "判定の根拠が無い要求", "複数の文を持つ段落"], "data")
    f.box("hard", 540, 230, 220, 108,
          ["二値で判定できる要求", "見出しの連番", "箇条書きの末尾の形", "時点に依存する語"], "data")
    f.edge("skill", "hook")
    f.edge("hook", "check")
    f.edge("skill", "soft")
    f.edge("hook", "mid")
    f.edge("check", "hard")
    f.text(60, 380, [
        "要求の強さを、その要求の性質に合わせる。判断を要する要求を check の error に置くと、",
        "人間が書いた文書が不合格になる。二値で判定できる要求を任意の層に置くと、守られない。",
    ])
    return f


def fig_targets():
    f = Figure("targets", 820, 400, "計測の対象の分離")
    f.box("src", 40, 40, 160, 56, ["Markdown", "入力"], "plain")
    f.box("parse", 240, 40, 160, 56, ["Document::parse", "ブロックに割る"], "plain")
    f.box("head", 470, 24, 140, 46, ["Heading", "見出し"], "data")
    f.box("prose", 470, 86, 140, 46, ["Prose", "地の文"], "data")
    f.box("item", 470, 148, 140, 46, ["ListItem", "箇条書き"], "data")
    f.box("other", 470, 210, 140, 46, ["Table / Quote", "表と引用"], "plain")
    f.box("vocab", 660, 110, 140, 62, ["body()", "語彙の指標", "漢語率ほか"], "layer")
    f.box("struct", 660, 196, 140, 62, ["prose()", "文構造の指標", "連用中止ほか"], "layer")
    f.box("hrule", 660, 24, 140, 62, ["headings()", "見出しの規則", "体言止めほか"], "layer")
    f.edge("src", "parse")
    f.edge("parse", "head")
    f.edge("parse", "prose")
    f.edge("parse", "item")
    f.edge("parse", "other")
    f.edge("head", "hrule")
    f.edge("prose", "vocab")
    f.edge("item", "vocab")
    f.edge("prose", "struct")
    f.text(40, 300, [
        "語彙の指標は地の文と箇条書きの両方を数える。出力の大半を箇条書きで書く書き手がおり、",
        "地の文だけに絞ると本文の8割以上を捨てることになる。文構造の指標は地の文だけを数える。",
        "見出しは語彙と文構造のどちらからも外す。章の題は文ではないため、文の規則が当たらない。",
    ])
    return f


def fig_rule_gate():
    f = Figure("rule-gate", 820, 430, "規則を採るかどうかの判定")
    f.box("idea", 40, 40, 170, 56, ["候補", "直感または文献"], "plain")
    f.box("human", 250, 40, 190, 56, ["人間のコーパスで", "発火率を測る"], "layer")
    f.box("high", 250, 150, 190, 62, ["発火率が高い", "人間も該当する"], "stop")
    f.box("reject", 250, 266, 190, 62, ["[rejected] へ記録", "再導入を禁じる"], "stop")
    f.box("low", 500, 150, 150, 62, ["発火率が低い", "AI だけ該当する"], "data")
    f.box("calib", 500, 266, 150, 62, ["閾値を較正", "型ごとに調整"], "layer")
    f.box("ship", 690, 266, 100, 62, ["採用"], "data")
    f.edge("idea", "human")
    f.edge("human", "high")
    f.edge("human", "low")
    f.edge("high", "reject")
    f.edge("low", "calib")
    f.edge("calib", "ship")
    f.text(40, 376, [
        "直感から立てた仮説は、測ると大半が成立しない。採る前に人間の文書での発火率を測る。",
        "人間の文書で発火する規則は、AI を見分ける規則ではなく、書き手を妨げる規則である。",
    ])
    return f


def fig_flow():
    f = Figure("flow", 860, 330, "文書を作る流れ")
    f.box("plot", 30, 50, 140, 76, ["plot", "節と問いを出す", "段落の意図を書く"], "layer")
    f.box("ok", 195, 50, 110, 76, ["人の承認", "構成を固める"], "note")
    f.box("brief", 330, 50, 130, 76, ["brief", "守る制約を出す", "執筆の前に渡す"], "layer")
    f.box("write", 485, 50, 110, 76, ["執筆", "初稿を書く"], "plain")
    f.box("hook", 620, 50, 120, 76, ["hook", "意図を確かめる", "判定はしない"], "layer")
    f.box("check", 765, 50, 70, 76, ["check", "1回"], "layer")
    f.box("fix", 765, 170, 70, 62, ["修正", "1回"], "data")
    f.edge("plot", "ok")
    f.edge("ok", "brief")
    f.edge("brief", "write")
    f.edge("write", "hook")
    f.edge("hook", "check")
    f.edge("check", "fix")
    f.text(30, 200, [
        "check と修正を繰り返さない。1回の check で全ての層の指摘が一覧で返るため、",
        "修正は1回で終わる。確認のための2回目までに留める。",
        "初稿がすでに良く、検査が微修正だけを担う状態を目指す。",
        "検査でようやくまともになる状態は望ましくない。",
    ])
    return f


def fig_threshold():
    f = Figure("threshold", 820, 300, "閾値の位置")
    f.box("hum", 90, 60, 250, 60, ["人間が書いた文書の範囲", "0.569 – 0.581"], "data")
    f.box("ai", 470, 60, 250, 60, ["AI が書いた文書の範囲", "0.629 – 0.665"], "stop")
    f.box("th", 350, 160, 110, 54, ["閾値 0.60", "この間に置く"], "note")
    f.edge("hum", "th", dashed=True)
    f.edge("ai", "th", dashed=True)
    f.text(90, 258, [
        "例は語彙の多様度（MATTR）である。人間の上端と AI の下端が離れている指標だけを採る。",
        "2つの範囲が重なる指標は、閾値をどこに置いても人間の文書を不合格にする。",
    ])
    return f


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else "."
    pathlib.Path(out).mkdir(parents=True, exist_ok=True)
    for build in (fig_layers, fig_targets, fig_rule_gate, fig_flow, fig_threshold):
        write(build(), out)


if __name__ == "__main__":
    main()

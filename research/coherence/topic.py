"""主題の移り方を測る。

Centering Theory は、結束した文章では隣り合う文が同じ対象へ焦点を保つとした。
日本語では主題が係助詞「は」で示され、継続する主題は省略されることが多い。
主題を数えるだけでなく、前の文の主題とどう繋がるかで分類する。

分類は4つである。

- 継続   … 直前の文と同じ主題を立てる
- 緩い転換 … 主題は変わるが、その単語が直前の文に現れている
- 急な転換 … 主題が変わり、その単語が直前の文に無い
- 省略   … 主題を立てない。直前の主題を引き継いでいる場合が多い

使い方: python topic.py <ディレクトリ> [...]
"""
import collections, pathlib, re, sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import comma as C

T = C.TAGGER
# 主題の核になる品詞。名詞句を後ろから拾う。
CORE = ("名詞", "接尾辞", "接頭辞", "記号")


# 主題の核にならない名詞。条件や時を示す節の末尾に立つ。
FORMAL = ("場合", "とき", "時", "際", "ため", "こと", "もの", "よう", "点", "ほう", "方", "うえ", "上")
# それ自体が前を指す単語。繋がっているとみなす。
ANAPHORIC = ("これ", "それ", "この", "その", "これら", "それら", "前者", "後者", "同", "本")


def topic_of(words):
    """文の中で最初の係助詞「は」「も」の直前にある名詞句を返す。

    条件や時を示す節の末尾（場合、とき、ため）は主題にしない。
    `判断した場合は` の `場合` は、文の主題ではなく従属節の末尾である。
    """
    for i, w in enumerate(words):
        if w.feature.pos2 == "係助詞" and w.surface in ("は", "も"):
            j = i - 1
            parts = []
            while j >= 0:
                x = words[j]
                if x.feature.pos1 in CORE or (
                    x.feature.pos2 == "格助詞" and x.surface == "の" and parts
                ):
                    parts.append(x.surface)
                    j -= 1
                    continue
                break
            if not parts:
                return None
            head = parts[0]
            if head in FORMAL:
                return None
            # 接尾辞だけが残った場合は主題として扱わない。
            # 語句が2つ以上あるなら、末尾が1文字でも名詞句として成り立つ。
            if len(parts) == 1 and len(head) <= 1 and head not in ANAPHORIC:
                return None
            # 直前が連体詞の指示詞であれば、前を指している。
            if j >= 0 and words[j].feature.pos1 == "連体詞" and words[j].surface in ANAPHORIC:
                return "＜前を指す＞"
            name = "".join(reversed(parts)).lstrip("の")
            if name in ANAPHORIC:
                return "＜前を指す＞"
            return name or None
    return None


def linked(topic, prev):
    """主題が直前の文に現れているか。部分一致も繋がりとみなす。

    `閾値の較正` と `閾値` のように、一方が他方を含む場合も同じ対象を指す。
    2文字未満の一致は偶然が多いため数えない。
    """
    for w in prev:
        if len(w) < 2:
            continue
        if w in topic or topic in w:
            return True
    return False


def content_words(words):
    return {w.surface for w in words if w.feature.pos1 in ("名詞", "動詞", "形容詞")}


def scan(path, count):
    text = C.prose(path.read_text(encoding="utf-8", errors="ignore"))
    for par in re.split(r"\n\s*\n", text):
        sents = [s.strip() for s in re.split(r"(?<=[。？！])", par) if len(s.strip()) >= 10]
        if len(sents) < 2:
            continue
        prev_topic = None
        prev_words = None
        for s in sents:
            words = list(T(s))
            if len(words) < 5:
                continue
            topic = topic_of(words)
            if prev_words is not None:
                count["文"] += 1
                if topic is None:
                    count["省略"] += 1
                elif topic == "＜前を指す＞":
                    count["緩い転換"] += 1
                elif prev_topic is not None and topic == prev_topic:
                    count["継続"] += 1
                elif linked(topic, content_words(prev_words)):
                    count["緩い転換"] += 1
                else:
                    count["急な転換"] += 1
                if topic:
                    count["主題"] += 1
            prev_topic, prev_words = topic, words


def listing(path):
    """急な転換にあたる文を並べる。書き直す箇所を示すために使う。"""
    text = C.prose(path.read_text(encoding="utf-8", errors="ignore"))
    for par in re.split(r"\n\s*\n", text):
        sents = [s.strip() for s in re.split(r"(?<=[。？！])", par) if len(s.strip()) >= 10]
        prev_words = None
        for s in sents:
            words = list(T(s))
            if len(words) < 5:
                continue
            topic = topic_of(words)
            if (prev_words is not None and topic and topic != "＜前を指す＞"
                    and not linked(topic, content_words(prev_words))):
                print("  主題「%s」 … %s" % (topic, s[:52]))
            prev_words = words


def main():
    if sys.argv[1:2] == ["--list"]:
        for q in sys.argv[2:]:
            print("==", q)
            listing(pathlib.Path(q))
        return
    print("%-14s %7s %8s %9s %9s %9s" % ("コーパス", "2文目+", "継続%", "緩い転換%", "急な転換%", "省略%"))
    for d in sys.argv[1:]:
        count = collections.Counter()
        for p in sorted(pathlib.Path(d).rglob("*.md")):
            try:
                scan(p, count)
            except Exception:
                continue
        n = count["文"]
        if n < 50:
            continue
        print("%-14s %7d %8.1f %9.1f %9.1f %9.1f" % (
            pathlib.Path(d).name, n,
            100 * count["継続"] / n, 100 * count["緩い転換"] / n,
            100 * count["急な転換"] / n, 100 * count["省略"] / n))


if __name__ == "__main__":
    main()

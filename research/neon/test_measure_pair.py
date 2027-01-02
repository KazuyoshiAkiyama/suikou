"""measure_pair.py の数え方を、数を手で確認できる文章で検査する。

使い方: python3 research/neon/test_measure_pair.py
"""
from measure_pair import features, paragraphs, sign_p

SHORT = "これは短い文である。"
LONG = "設定を変更した後にサーバーを再起動すると、新しい閾値が次の検査から適用される。"
REASON = "閾値が低いため、警告が増える。"
CONJUNCTIONS = ["そのため、警告が増える。", "このため、警告が増える。"]


def main():
    text = "# 見出し\n\n" + SHORT + "\n" + LONG + "\n\n- 箇条書きである。\n\n| 表 |\n\n```\nコードである。\n```\n"
    assert paragraphs(text) == [SHORT + LONG]

    assert features("\n\n".join([LONG] * 19)) is None
    assert features("\n\n".join([SHORT] * 20)) is None

    r = features("\n\n".join([SHORT] * 10 + [LONG] * 30))
    assert r["20字以下の文%"] == 25
    assert r["文長の中央（字）"] == len(LONG)

    r = features("\n\n".join([LONG] * 20 + [REASON] * 10 + CONJUNCTIONS * 5))
    assert r["「ため、」の節/百文"] == 25

    assert sign_p(12, 0) == 2 / 2**12
    assert sign_p(0, 0) == 1
    print("ok")


if __name__ == "__main__":
    main()

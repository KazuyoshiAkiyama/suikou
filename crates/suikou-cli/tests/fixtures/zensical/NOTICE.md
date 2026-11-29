# テストの素材の由来

`site/` の HTML は、Zensical 0.1.4 が `content/` の Markdown から生成した出力である。`suikou review` が実際の生成器の出力を扱えることを確かめるために置いている。様式と script のファイルは含めていない。

この HTML には次の素材が含まれる。

- Zensical のテンプレートが出力する markup。MIT License、Copyright (c) 2025-2026 Zensical and contributors。<https://zensical.org/>
- Lucide のアイコン。ISC License、Lucide Contributors。Feather 由来の部分は MIT License、Copyright (c) 2013-2026 Cole Bemis。<https://lucide.dev/license>

素材を作り直す手順は次のとおりである。`content/` を `docs/` として置いた Zensical の構成を作り、`zensical build` を実行し、HTML と `sitemap.xml` だけを `site/` へ写す。

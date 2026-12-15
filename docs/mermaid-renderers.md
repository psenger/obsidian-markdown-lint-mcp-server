# Mermaid renderer evaluation

The server’s SVG exports should reproduce what readers see in Obsidian, including layout, connector routing, labels, shapes, and author-defined styling. Obsidian 1.15 switched its built-in Mermaid rendering to Pele. Server builds, Docker images, and tests must run without JavaScript, TypeScript, Node.js, or npm. [Obsidian 1.15 release notes](https://obsidian.md/changelog/2026-10-22-desktop-v1.15.0/)

## Why move on from Merman

Merman’s visual fidelity was unacceptable for Obsidian-style exports. The exported library journey lost the line connecting its scores and moved the legend. The museum mindmap arranged the branches radially instead of spreading them left and right. The original Block export compressed labels and used diagonal connectors where Obsidian routed them horizontally and vertically. C4 left substantial whitespace around small labels, and Agentflow lost custom colors and misplaced the `Exhibit editor` title. The Event modeling export put all six card labels inside HTML `foreignObject` elements, which disappeared when rasterized with librsvg. Local fixes improved individual cases, but generating a valid SVG alone left these visual defects undetected. [Merman](https://github.com/Latias94/merman)

## Alternatives

| Renderer | Fit for this project |
| --- | --- |
| Pelago | Selected renderer. It is a dependency-free Rust port of Pele with standalone SVG output and documented support for Block, Architecture, C4, and Agentflow. [Pelago](https://github.com/lazy-mutex/pelago) |
| Bezel Mermaid | Another Rust port of Pele. Its crate documents a Pele 1.6.0 baseline and Bezel styling. Compare both against the target Obsidian version if we evaluate it. [Bezel Mermaid](https://docs.rs/bezel-mermaid/latest/mermaid/) |
| Rusty Mermaid | Independent Rust renderer with Block, Architecture, and C4 in its published coverage. Agentflow coverage is unverified. [Rusty Mermaid](https://github.com/base58ed/rusty-mermaid#supported-diagrams) |
| Selkie | Native Rust renderer that targets Mermaid.js compatibility. Its visual match to Obsidian’s Pele needs a separate test. [Selkie](https://github.com/btucker/selkie) |
| mermaid-rs-renderer | Native renderer for common diagram types. Its published coverage omits Block, Architecture, and C4. [Supported diagram types](https://mohammadraziei.github.io/mmdr/backends/#diagram-support) |

## Initial Pelago trial

The trial built a pinned Pelago revision offline with Cargo and rendered the [gallery and stress fixtures](../test-obsidian-vault/Mermaid%20Gallery.md). All **55 diagrams** produced parseable SVGs containing drawing elements, including 43 gallery diagrams and 12 numbered stress diagrams. This was a direct renderer trial. The server and Docker integration were outside the test. [Trial revision](https://github.com/lazy-mutex/pelago/tree/12676af43b6e9cd5046f5af0403a3666329eb001)

| Fixture | What the comparison showed |
| --- | --- |
| Block | Pelago is closer to the Obsidian screenshot. It uses rounded corners, wraps the labels, and routes the arrow from Ticket desk down and then across to Reservation queue. |
| Library journey | Pelago closely follows the saved Pele reference, including the connected scores and the legend below the chart. |
| Museum mindmap | Pelago closely follows the saved Pele reference, with colored branches extending from both sides. |
| Venn | Merman puts the third circle above the other two and draws long overlap labels on single lines. Pelago puts the third circle below and wraps the labels into their regions, consistent with the layout reported in Obsidian. |
| Agentflow | Pelago left-aligns `Exhibit editor` and preserves the dashed glossary connector. The group border and final node still differ from the Obsidian screenshot’s pink border and purple node. |
| Event modeling | Pelago renders all six card labels as native SVG text and uses vertical connectors for this fixture. The saved Merman SVG has diagonal connectors and loses all six card labels in a standalone librsvg preview. The layout and colors still need comparison with the live Obsidian diagram. |
| C4 and Architecture | Pelago's layouts differ visibly from the earlier Merman exports. Visual parity with Obsidian is still unverified. |

## Server integration

The server uses Pelago for Mermaid exports and retains the existing SVG metadata format. The MCP vault test rendered and rasterized all 57 diagrams, checked the Markdown image links, and recovered the exact original Mermaid blocks. The numbered stress fixtures retain their saved Obsidian references. The gallery's expected attachments use Pelago.

The flowchart comparison confirmed that both renderers emit the tested class colors, font settings, and link styling. Neither exported the tested raw `themeCSS` rule. A standalone SVG also carries its own styling when displayed as a Markdown image, so Obsidian’s live theme can differ from the export.

## Render latency

Native release builds of Pelago (`07567f6`) and Merman (`8269239`) were timed on the same arm64 Mac over MCP stdio. Each warm case used 40 measured requests after three warm-ups. A multi-diagram note was sent in one request. The table is from the second run.

| Request | Merman median / p95 (ms) | Pelago median / p95 (ms) |
| --- | ---: | ---: |
| Fresh server process through first Venn export | 8.93 / 9.87 | 4.92 / 5.49 |
| Venn | 1.01 / 1.11 | 0.50 / 0.57 |
| Flowchart gallery | 6.78 / 7.00 | 1.70 / 1.77 |
| C4 gallery | 3.81 / 3.93 | 1.92 / 2.05 |
| Regional ingestion stress fixture | 19.35 / 19.79 | 12.28 / 12.56 |
| Order batch sequence stress fixture | 5.30 / 5.45 | 7.34 / 7.49 |

Pelago was faster in four of the five warm cases. The large sequence fixture took about 38% longer. Fresh-process timings used 10 launches per server. The first run had startup p95 outliers of 1,543 ms for Merman and 1,083 ms for Pelago. The cause is unverified.

These timings compare two Rust renderers. The former TypeScript server and the full Obsidian workflow over Docker HTTP remain unmeasured. [Run the benchmark locally](../CONTRIBUTING.md#mermaid-benchmark).

//! Mermaid diagram and Markdown fence previews for `WaterUI`.

use waterui::app::{App, Windows};
use waterui::prelude::*;
use waterui::preview;
use waterui_mermaid::{MermaidFences, mermaid};

const FLOWCHART_SHAPES: &str = "\
flowchart LR
    rect[Rectangle] --> round(Rounded)
    round --> stadium([Stadium])
    stadium --> sub[[Subroutine]]
    sub --> db[(Database)]
    db --> circ((Circle))
    circ --> dbl(((Double)))
    dbl --> asym>Asymmetric]
    asym --> dia{Diamond}
    dia --> hex{{Hexagon}}
    hex --> par[/Parallelogram/]
    par --> trap[/Trapezoid\\]
    rect -.-> dia
    rect ==> hex
    rect --o circ
    rect --x db
    rect <--> stadium
";

const FLOWCHART_DECISION: &str = "\
flowchart TD
    A[Start] --> B{Ready?}
    B -->|yes| C([Go])
    B -->|no| D[(Wait)]
    D --> A
";

const FLOWCHART_SUBGRAPHS: &str = "\
flowchart TD
    subgraph Ingest
        A[Read] --> B[Parse]
    end
    subgraph Serve
        C[Render] --> D{Cached?}
        D -->|no| E[(Store)]
    end
    B --> C
    E --> A
";

const SEQUENCE_CONVERSATION: &str = "\
sequenceDiagram
    participant Alice
    actor Bob
    Alice->>Bob: hello
    Bob-->>Alice: hi
    Note right of Bob: thinking
";

const SEQUENCE_FRAGMENTS: &str = "\
sequenceDiagram
    participant Alice
    participant Bob
    loop every minute
        Alice->>Bob: poll
    end
    alt is ready
        Bob-->>Alice: yes
    else is not
        Bob-->>Alice: no
    end
";

#[preview(width = 1400, height = 700)]
fn flowchart_shapes_preview() -> impl View {
    mermaid(FLOWCHART_SHAPES)
}

#[preview(width = 800, height = 600)]
fn flowchart_decision_preview() -> impl View {
    mermaid(FLOWCHART_DECISION)
}

#[preview(width = 700, height = 700)]
fn flowchart_subgraphs_preview() -> impl View {
    mermaid(FLOWCHART_SUBGRAPHS)
}

#[preview(width = 900, height = 700)]
fn sequence_conversation_preview() -> impl View {
    mermaid(SEQUENCE_CONVERSATION)
}

#[preview(width = 900, height = 700)]
fn sequence_fragments_preview() -> impl View {
    mermaid(SEQUENCE_FRAGMENTS)
}

#[preview(width = 800, height = 1000)]
fn markdown_document_preview() -> impl View {
    scroll(include_markdown!("example.md").padding()).hooks(MermaidFences)
}

/// Builds the Mermaid example app, showing the Markdown document with rendered diagrams.
pub fn app(env: Environment) -> App<impl Windows> {
    App::new(env).window(Window::new("", markdown_document_preview))
}

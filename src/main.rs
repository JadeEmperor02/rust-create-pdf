use printpdf::*;
use std::fs::*;
use std::io::*;

fn main() {
    let mut doc = PdfDocument::new("My first PDF");

    let font_bytes = std::fs
        ::read("assets/RobotoCondensed-ExtraLight.ttf")
        .expect("Failed to read font file");

    let mut warnings = Vec::new();
    let parsed_font = ParsedFont::from_bytes(&font_bytes, 0, &mut warnings).expect(
        "Failed to parse font"
    );

    // Add the parsed font to the document
    let font = doc.add_font(&parsed_font);

    let page1_contents = vec![
        Op::WriteText {
            items: vec![TextItem::Text("Hello, World".to_string())],
            font,
        },
        Op::Marker { id: "debugging-marker".to_string() }
    ];
    let page1 = PdfPage::new(Mm(210.0), Mm(250.0), page1_contents);
    let mut warnings = Vec::<PdfWarnMsg>::new();

    let pdf_bytes: Vec<u8> = doc
        .with_pages(vec![page1])
        .save(&PdfSaveOptions::default(), &mut warnings);

    let mut file = File::create("output.pdf").expect("failed to create file");
    file.write_all(&pdf_bytes).expect("failed to write to file")
}

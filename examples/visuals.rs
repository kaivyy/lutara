use lutara::{Badge, Card, Column, ProgressBar, Rect, Ui};

fn main() {
    let mut ui = Ui::default();
    let job = Column::nested("job")
        .badge(Badge::new("status", "Rendering"))
        .progress_bar(ProgressBar::new("progress", "Preview", 50));
    ui.set_view(Column::new("page", Rect::new(0, 0, 320, 140)).card(Card::new("Artwork", job)));
    let percent = ui.semantics().find_map(|node| node.progress).unwrap();
    assert_eq!(percent, 50);
    println!("Preview {percent}%");
}

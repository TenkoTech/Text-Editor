//! Source and log reader. Follow is a view preference, never a file edit.
use tenko_data_viewer::{event_key, json, Source, Ui, Value, Viewer};

tenko_data_viewer::export_viewer!(Text);

#[derive(Default)]
struct Text {
    source: Source,
    follow: bool,
    summary: String,
}

impl Viewer for Text {
    fn defaults(&mut self, settings: &Value) {
        self.source.restore(&json!({"numbers": settings["line-numbers"] == true}));
        self.follow = settings["follow-end"] == true;
        if self.follow { self.source.show_end(); }
    }

    fn load(&mut self, path: &str, text: String) -> Result<(), String> {
        if !text.is_empty() && self.source.text() == text { return Ok(()); }
        if text.contains('\0') { return Err("This looks like binary data. Choose a UTF-8 text file.".into()); }
        let kind = path.rsplit_once('.').map_or("Text", |(_, ext)| ext);
        let linebreaks = text.bytes().filter(|&b| b == b'\n').count();
        let windows = text.matches("\r\n").count();
        let endings = match (linebreaks, windows) {
            (0, _) => "Single line",
            (_, 0) => "LF",
            (n, w) if n == w => "CRLF",
            _ => "Mixed line endings",
        };
        let bytes = text.len();
        let encoding = if text.starts_with('\u{feff}') { "UTF-8 BOM" } else { "UTF-8" };
        self.source.load(text);
        self.summary = format!("{} · {} lines · {bytes} bytes · {encoding} · {endings}",kind.to_uppercase(),self.source.lines);
        if self.follow { self.source.show_end(); }
        Ok(())
    }

    fn draw(&mut self, ui: &mut Ui) {
        ui.check("toolbar", "follow", "Follow end", self.follow);
        ui.caption("summary", &self.summary);
        self.source.draw(ui);
    }

    fn event(&mut self, event: &Value) -> bool {
        match event_key(event) {
            ("change", "follow") => {
                self.follow = event["value"] == true;
                if self.follow { self.source.show_end(); }
                true
            }
            (_, action) => {
                if !self.source.event(event) { return false; }
                if action != "numbers" { self.follow = false; }
                true
            }
        }
    }

    fn save(&self) -> Value { json!({"source":self.source.save(),"follow":self.follow}) }
    fn restore(&mut self, state: &Value) {
        self.source.restore(state.get("source").unwrap_or(state));
        self.follow = state["follow"] == true;
    }
}

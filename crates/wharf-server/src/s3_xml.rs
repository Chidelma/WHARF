pub struct S3Xml {
    text: String,
}

impl S3Xml {
    const HEADER: &'static str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>";
    const NAMESPACE: &'static str = "http://s3.amazonaws.com/doc/2006-03-01/";

    pub fn document() -> Self {
        Self {
            text: Self::HEADER.to_string(),
        }
    }

    pub fn open_root(&mut self, tag: &str) {
        self.text
            .push_str(&format!("<{tag} xmlns=\"{}\">", Self::NAMESPACE));
    }

    pub fn open(&mut self, tag: &str) {
        self.text.push_str(&format!("<{tag}>"));
    }

    pub fn close(&mut self, tag: &str) {
        self.text.push_str(&format!("</{tag}>"));
    }

    pub fn text(&mut self, tag: &str, value: &str) {
        self.text
            .push_str(&format!("<{tag}>{}</{tag}>", Self::escaped(value)));
    }

    pub fn finish(self) -> String {
        self.text
    }

    fn escaped(value: &str) -> String {
        value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }
}

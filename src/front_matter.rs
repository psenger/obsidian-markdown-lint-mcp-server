use serde_json::{Map, Value};

pub(crate) struct FrontMatter<'a> {
    pub bom: &'a str,
    pub document: &'a str,
    pub yaml: Option<&'a str>,
    pub opening: &'a str,
    pub rest: &'a str,
}

impl<'a> FrontMatter<'a> {
    pub fn split(content: &'a str) -> Self {
        let document = content.strip_prefix('\u{feff}').unwrap_or(content);
        let bom = &content[..content.len() - document.len()];
        let mut parts = Self {
            bom,
            document,
            yaml: None,
            opening: "",
            rest: document,
        };

        let Some((opening, rest)) = document.split_once('\n') else {
            return parts;
        };
        if !matches!(opening.trim_end(), "---" | "---yaml") {
            return parts;
        }

        let mut offset = 0;
        for line in rest.split_inclusive('\n') {
            if line.trim_end() == "---" {
                parts.opening = &document[..opening.len() + 1];
                parts.yaml = Some(&rest[..offset]);
                parts.rest = &rest[offset..];
                break;
            }
            offset += line.len();
        }
        parts
    }

    pub fn data(&self) -> Result<Map<String, Value>, String> {
        match self.yaml {
            Some(yaml) => serde_saphyr::from_str::<Option<Map<String, Value>>>(yaml)
                .map(Option::unwrap_or_default)
                .map_err(|error| format!("Invalid YAML front matter: {error}")),
            None => Ok(Map::new()),
        }
    }

    pub fn body(&self) -> &'a str {
        if self.yaml.is_some() {
            self.rest.split_once('\n').map_or("", |(_, body)| body)
        } else {
            self.document
        }
    }

    pub fn mark_mermaid_source(&self) -> Result<String, String> {
        const KEY: &str = "mermaid_svg_source";
        const VALUE: &str = "base64-embedded";

        let eol = if self
            .document
            .lines()
            .next()
            .is_some_and(|line| self.document.as_bytes().get(line.len()) == Some(&b'\r'))
        {
            "\r\n"
        } else {
            "\n"
        };

        let Some(yaml) = self.yaml else {
            return Ok(format!(
                "{}---{eol}{KEY}: {VALUE}{eol}---{eol}{}",
                self.bom, self.document
            ));
        };
        let mut data = self.data()?;
        if data.get(KEY).and_then(Value::as_str) == Some(VALUE) {
            return Ok(format!("{}{}", self.bom, self.document));
        }

        // Prefer inserting a line so comments and quotes stay intact. A flow
        // mapping or an existing key may need to be serialized as a whole.
        data.insert(KEY.into(), Value::String(VALUE.into()));
        let appended = format!("{yaml}{KEY}: {VALUE}{eol}");
        let updated = if serde_saphyr::from_str::<Map<String, Value>>(&appended)
            .as_ref()
            .ok()
            == Some(&data)
        {
            appended
        } else {
            serde_saphyr::to_string(&data)
                .map_err(|error| error.to_string())?
                .replace('\n', eol)
        };
        Ok(format!(
            "{}{}{updated}{}",
            self.bom, self.opening, self.rest
        ))
    }
}

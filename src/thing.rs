use serde_json::{Map, Value};

const CONTEXT: &str = "https://schema.org";

/// One thing a page describes, such as a product, an article, or an organization.
///
/// ```
/// use json_ld::Thing;
///
/// let recipe = Thing::new("Recipe")
///     .set("name", "Sourdough bread")
///     .set("prepTime", "PT30M")
///     .set("recipeIngredient", vec!["Flour", "Water", "Salt"])
///     .set("author", Thing::new("Person").set("name", "Anna Muster"));
///
/// assert_eq!(recipe.to_value()["author"]["name"], "Anna Muster");
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct Thing {
    kind: String,
    properties: Map<String, Value>,
}

impl Thing {
    /// Starts a thing of a [schema.org type](https://schema.org/docs/full.html), such as
    /// `Recipe` or `JobPosting`.
    pub fn new(kind: &str) -> Self {
        Self {
            kind: kind.to_owned(),
            properties: Map::new(),
        }
    }

    /// Sets a property. The value may be text, a number, a boolean, another [`Thing`], or a
    /// `Vec` of any of them.
    ///
    /// An empty text and an empty list are left out, because search engines report empty
    /// properties as errors. So a value that may be missing needs no `if` around it.
    pub fn set(mut self, property: &str, value: impl Into<Value>) -> Self {
        let value = value.into();
        let empty = match &value {
            Value::Null => true,
            Value::String(text) => text.trim().is_empty(),
            Value::Array(entries) => entries.is_empty(),
            _ => false,
        };

        if empty {
            self.properties.remove(property);
        } else {
            self.properties.insert(property.to_owned(), value);
        }

        self
    }

    /// Sets a property when there is a value, and leaves it out when there is none.
    pub fn set_some(self, property: &str, value: Option<impl Into<Value>>) -> Self {
        match value {
            Some(value) => self.set(property, value),
            None => self,
        }
    }

    /// Gives the thing an `@id`, the address other things refer to it by. Use the page's
    /// address with a fragment, such as `https://example.com/#organization`.
    pub fn id(self, id: &str) -> Self {
        self.set("@id", id)
    }

    /// The thing as JSON-LD, with the schema.org context.
    pub fn to_value(&self) -> Value {
        let mut value = self.without_context();
        if let Value::Object(object) = &mut value {
            object.insert("@context".to_owned(), CONTEXT.into());
        }

        value
    }

    /// The thing as a JSON text.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    /// The thing as a `<script type="application/ld+json">` element, to put into a page's head.
    /// The output is safe whatever the values hold.
    pub fn to_script(&self) -> String {
        script_of(&self.to_value())
    }

    /// The JSON of [`Thing::to_script`] without the element around it, for a page that writes
    /// the `<script>` element itself, such as a React component. Like the script, it is safe to
    /// put into HTML.
    pub fn to_html_safe_json(&self) -> String {
        html_safe(&self.to_value())
    }

    fn without_context(&self) -> Value {
        let mut object = self.properties.clone();
        object.insert("@type".to_owned(), self.kind.clone().into());

        Value::Object(object)
    }
}

/// A nested thing needs no context of its own: it has its parent's.
impl From<Thing> for Value {
    fn from(thing: Thing) -> Self {
        thing.without_context()
    }
}

/// Several things of one page, written as one script.
#[derive(Debug, Clone, PartialEq)]
pub struct Graph(Vec<Thing>);

/// Puts several things of one page into one script, as an `@graph`.
///
/// ```
/// let page = json_ld::graph([
///     json_ld::organization("Muster AG", "https://muster.example").id("https://muster.example/#organization"),
///     json_ld::website("Muster", "https://muster.example"),
/// ]);
///
/// assert_eq!(page.to_value()["@graph"][1]["@type"], "WebSite");
/// ```
pub fn graph(things: impl IntoIterator<Item = Thing>) -> Graph {
    Graph(things.into_iter().collect())
}

impl Graph {
    /// The things as JSON-LD, with the schema.org context.
    pub fn to_value(&self) -> Value {
        let things: Vec<Value> = self.0.iter().map(Thing::without_context).collect();

        serde_json::json!({ "@context": CONTEXT, "@graph": things })
    }

    /// The things as a JSON text.
    pub fn to_json(&self) -> String {
        self.to_value().to_string()
    }

    /// The things as a `<script type="application/ld+json">` element.
    pub fn to_script(&self) -> String {
        script_of(&self.to_value())
    }

    /// The JSON of [`Graph::to_script`] without the element around it. See
    /// [`Thing::to_html_safe_json`].
    pub fn to_html_safe_json(&self) -> String {
        html_safe(&self.to_value())
    }
}

fn script_of(value: &Value) -> String {
    format!(
        r#"<script type="application/ld+json">{}</script>"#,
        html_safe(value)
    )
}

/// HTML ends a script at the first `</script`, whatever JSON thinks of it. So the characters
/// HTML cares about are written as JSON escapes, which every JSON reader turns back.
fn html_safe(value: &Value) -> String {
    value
        .to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_cannot_end_the_script() {
        let hostile = "</script><script>alert(1)</script> & <!-- \u{2028}";
        let script = Thing::new("Product").set("name", hostile).to_script();
        let json = script
            .strip_prefix(r#"<script type="application/ld+json">"#)
            .and_then(|rest| rest.strip_suffix("</script>"))
            .expect("one script element");

        assert!(!json.contains('<') && !json.contains('>') && !json.contains('&'));
        let read: Value = serde_json::from_str(json).expect("still JSON");
        assert_eq!(read["name"], hostile);
        assert_eq!(
            Thing::new("Product")
                .set("name", hostile)
                .to_html_safe_json(),
            json
        );
    }

    #[test]
    fn empty_values_are_left_out() {
        let thing = Thing::new("Person")
            .set("name", "Anna")
            .set("email", "  ")
            .set("sameAs", Vec::<String>::new())
            .set_some("telephone", None::<String>)
            .set_some("jobTitle", Some("Baker"));

        assert_eq!(
            thing.to_value(),
            serde_json::json!({ "@context": "https://schema.org", "@type": "Person", "name": "Anna", "jobTitle": "Baker" })
        );
    }

    #[test]
    fn only_the_outermost_thing_has_a_context() {
        let article = Thing::new("Article").set("author", Thing::new("Person").set("name", "Anna"));
        let value = article.to_value();

        assert_eq!(value["@context"], "https://schema.org");
        assert!(value["author"].get("@context").is_none());
        assert_eq!(value["author"]["@type"], "Person");
    }
}

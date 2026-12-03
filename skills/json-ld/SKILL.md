---
name: json-ld
description: Writes schema.org structured data (JSON-LD) for the pages of a Laravel for Rust application, with the json-ld-for-laravel-rust package. It describes products with price and rating, articles, organizations, local businesses, events, breadcrumbs, and FAQs, and writes them as a `<script type="application/ld+json">` element that is safe to put into HTML. Use when the user asks for structured data, schema.org markup, JSON-LD, rich results or rich snippets, stars or prices in Google's results, SEO markup for a product, article, event, or FAQ page, or when code builds an ld+json script by hand.
---

# JSON-LD

Reach for the `json_ld` crate whenever the application tells search engines what one of its own pages is. Don't build the JSON with `json!` and a template: a value that holds `</script>` ends the element and runs as a script, and empty properties are reported as errors. The crate escapes for HTML and leaves empty values out.

Don't use it for:

- **Reading the structured data of another page.** That is `json-ld-reader-for-laravel-rust`. A link preview (title, description, image) is `open-graph-for-laravel-rust`.
- **Titles, descriptions, and Open Graph tags** of the application's pages. That is the framework's `laravel::head`.
- **An application that already writes its structured data with the framework's `Head::new().schema(..)`** (passed to `laravel::head::merge`). Stay with what it uses. This crate is for the script or the JSON as a value of its own (a view variable, an Inertia prop, an email, an API), for several things in one `@graph`, and for records with values that may be empty, which the framework's schema refuses.

There is no service provider, no configuration, no command, and no MCP tool. It is a plain library with `serde_json` as its only dependency.

## Core usage

```rust
// `product` is the application's own record.
let thing = json_ld::product("Sauerteigbrot")
    .set("image", "https://shop.example/brot.jpg")
    .set("description", product.description.as_str()) // left out when empty
    .set_some("sku", product.sku.as_deref())          // left out when None
    .set("aggregateRating", json_ld::rating(4.8, 127))
    .set("offers", json_ld::offer(7.5, "CHF").set("availability", json_ld::IN_STOCK));

let script: String = thing.to_script();
// <script type="application/ld+json">{"name":"Sauerteigbrot", … ,
//   "offers":{"price":"7.50","priceCurrency":"CHF","availability":"https://schema.org/InStock","@type":"Offer"},
//   "@type":"Product","@context":"https://schema.org"}</script>
```

Starters, each a function that returns a `Thing` with the required properties set:

| Function | Type | Add with `set` |
| --- | --- | --- |
| `organization(name, url)`, `website(name, url)` | `Organization`, `WebSite` | `logo`, `sameAs` |
| `person(name)` | `Person` | `url`, `jobTitle` |
| `article(headline)` | `Article` | `image`, `datePublished`, `dateModified`, `author` |
| `product(name)` | `Product` | `image`, `description`, `sku`, `brand`, `offers`, `aggregateRating` |
| `offer(price: f64, currency)` | `Offer` | `availability`: `IN_STOCK`, `OUT_OF_STOCK`, `PRE_ORDER`; `url` |
| `rating(value: f64, reviews: u64)` | `AggregateRating` | |
| `local_business(name)`, `postal_address(street, postcode, city, country)` | `LocalBusiness`, `PostalAddress` | `address`, `telephone`, `openingHours` |
| `event(name, start)` | `Event` | `endDate`, `location`, `offers` |
| `breadcrumbs([(name, url), …])` | `BreadcrumbList` | |
| `faq([(question, answer), …])` | `FAQPage` | |

Any other schema.org type: `json_ld::Thing::new("Recipe")`, `Thing::new("Bakery")`, `Thing::new("NewsArticle")`.

## Common tasks

**Put it into a view.** Pass the script as markup, and write `{{ structured_data }}` in the layout's `<head>`:

```rust
use laravel::prelude::*;

view("products.show", data! { product })
    .with_html("structured_data", laravel::view::Html::raw(thing.to_script()))
```

**Put it into an Inertia page.** Pass `to_html_safe_json()` as a text prop, and write the element in React:

```rust
use laravel::inertia::{self, props};

inertia::render("Products/Show", props! { product, jsonLd => thing.to_html_safe_json() })
```

```tsx
<script type="application/ld+json" dangerouslySetInnerHTML={{ __html: jsonLd }} />
```

**Several things on one page.** One script with an `@graph`. Give a thing an `id`, and refer to it with `json!({ "@id": .. })`:

```rust
let page = json_ld::graph([
    json_ld::organization("Muster AG", "https://muster.example").id("https://muster.example/#organization"),
    json_ld::article("Unser neues Brot")
        .set("datePublished", "2026-12-02")
        .set("author", json_ld::person("Anna Muster"))
        .set("publisher", serde_json::json!({ "@id": "https://muster.example/#organization" })),
    json_ld::breadcrumbs([("Start", "https://muster.example/"), ("Blog", "https://muster.example/blog")]),
]);
let script = page.to_script();
```

**Lists from the application's data.** `breadcrumbs` and `faq` take any iterator of pairs: `json_ld::faq(questions.iter().map(|entry| (&entry.question, &entry.answer)))`. A property with several values takes a `Vec`: `.set("image", vec![first_url, second_url])`.

## Mistakes to avoid

- Never write `to_json()` or `to_value()` into HTML, not even through `JSON.stringify`: they aren't escaped. `to_script()` and `to_html_safe_json()` are.
- Don't let the template escape the script a second time (`{{ script }}` of a plain string shows it as text), and don't wrap `to_script()` in another `<script>` element.
- `set` takes `&str` or `String`, not `&String`: write `.set("description", product.description.as_str())`.
- `set` takes ownership and returns the thing. Chain the calls, or reassign: `thing = thing.set(..)`.
- No `if` around values that may be missing. `set` leaves out empty text and empty lists, `set_some` leaves out `None`.
- `offer` takes the price as `f64` and writes `"7.50"`. Don't format it yourself, and pass the currency as its ISO code (`CHF`), not a sign.
- Use complete addresses (`https://…`) and ISO 8601 dates (`2026-12-02`, `2027-03-14T19:30:00+01:00`).
- Don't assert on the order of the properties in the text. In a Laravel for Rust application it is the order they were set in, with `@type` and `@context` last. Without `serde_json`'s `preserve_order` feature, which the framework turns on, it is the order of the alphabet. Compare `to_value()` instead.
- Describe only what a visitor sees on the page. Search engines penalize structured data the page doesn't show.

## Testing

Assert on `to_value()`, which is a `serde_json::Value`:

```rust
let value = json_ld::offer(7.5, "CHF").to_value();

assert_eq!(value["@type"], "Offer");
assert_eq!(value["price"], "7.50");
```

Check a finished page with Google's Rich Results Test and the Schema Markup Validator. README "Checking the result" has the links.

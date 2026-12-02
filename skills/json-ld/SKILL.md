---
name: json-ld
description: Writes schema.org structured data (JSON-LD) for the pages of a Laravel for Rust application with the json-ld-for-laravel-rust package: organizations, articles, products, breadcrumbs, FAQs, events. Use when adding structured data for search engines, rich results, or a `<script type="application/ld+json">` tag.
---

# JSON-LD

Build structured data with the `json_ld` crate instead of writing JSON by hand: it escapes for HTML, leaves out empty values, and knows the common types.

```rust
use json_ld::{Thing, article, breadcrumbs, graph, organization};

let publisher = organization("Shop AG", "https://shop.example").set("logo", "https://shop.example/logo.png");
let page = article("Sauerteigbrot backen")
    .set("url", "https://shop.example/blog/brot")
    .set("datePublished", "2026-12-02")
    .set_some("image", post.image_url.as_deref())
    .set("publisher", publisher);

let tag = graph([page, breadcrumbs([("Blog", "https://shop.example/blog"), ("Brot", "https://shop.example/blog/brot")])]).to_script();
```

- Starters: `organization`, `website`, `person`, `article`, `product`, `offer`, `rating`, `local_business`, `postal_address`, `event`, `breadcrumbs`, `faq`. Anything else: `Thing::new("Recipe")`.
- `set(name, value)` takes text, numbers, booleans, other `Thing`s, and lists. `set_some` skips `None`.
- `to_script()` returns the whole `<script type="application/ld+json">` tag, safe to put into HTML. With Inertia, pass `to_html_safe_json()` as a text prop and write it into the tag with `dangerouslySetInnerHTML`. Never write `to_value()` or `to_json()` into HTML: they aren't escaped, and a value holding `</script>` would end the tag and run as a script.
- Use full URLs, ISO 8601 dates, and prices as text with a `priceCurrency`. Availability: `json_ld::IN_STOCK`, `OUT_OF_STOCK`, `PRE_ORDER`.
- Only describe what the visitor can see on the page. Search engines penalize structured data the page doesn't show.
- Check the result with Google's Rich Results Test and the Schema Markup Validator.

To read JSON-LD from other pages, use `json-ld-reader-for-laravel-rust`.

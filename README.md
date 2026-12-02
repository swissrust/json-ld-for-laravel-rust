# JSON-LD for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/json-ld-for-laravel-rust.svg)](https://crates.io/crates/json-ld-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/json-ld-for-laravel-rust)](https://docs.rs/json-ld-for-laravel-rust)
[![tests](https://github.com/swissrust/json-ld-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/json-ld-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Writes [JSON-LD](https://json-ld.org) structured data for your pages.

Structured data tells search engines what a page is about in a form they don't have to guess: this is a product, it costs this much, it has these ratings. They reward it with results that show prices, stars, breadcrumbs, and answers.

```rust
let product = json_ld::product("Sauerteigbrot")
    .set("image", "https://shop.example/brot.jpg")
    .set("aggregateRating", json_ld::rating(4.8, 127))
    .set("offers", json_ld::offer(7.5, "CHF").set("availability", json_ld::IN_STOCK));

product.to_script()
```

```html
<script type="application/ld+json">{"@context":"https://schema.org","@type":"Product","aggregateRating":{"@type":"AggregateRating","ratingValue":4.8,"reviewCount":127},"image":"https://shop.example/brot.jpg","name":"Sauerteigbrot","offers":{"@type":"Offer","availability":"https://schema.org/InStock","price":"7.50","priceCurrency":"CHF"}}</script>
```

To read the structured data of other pages, see [JSON-LD Reader for Laravel Rust](https://github.com/swissrust/json-ld-reader-for-laravel-rust).

## Installation

```shell
cargo add json-ld-for-laravel-rust
```

There is nothing to register and nothing to configure. The crate's only dependency is `serde_json`, and it works in any Rust program.

## Usage

### Describing a thing

`Thing::new` starts a thing of any [schema.org type](https://schema.org/docs/full.html), and `set` gives it a property. A value may be text, a number, a boolean, another thing, or a `Vec` of any of them:

```rust
use json_ld::Thing;

let recipe = Thing::new("Recipe")
    .set("name", "Sauerteigbrot")
    .set("prepTime", "PT30M")
    .set("recipeIngredient", vec!["Mehl", "Wasser", "Salz"])
    .set("author", json_ld::person("Anna Muster"));
```

**Empty values are left out.** Search engines report an empty property as an error, so `set` skips empty text and empty lists, and `set_some` skips `None`. A value that may be missing needs no `if` around it:

```rust
json_ld::product(&product.name)
    .set("description", &product.description)   // left out when empty
    .set_some("sku", product.sku.as_deref())    // left out when None
```

### The common things

These start a thing with the properties search engines require of it. Add the rest with `set`.

| Function | Thing | Worth adding |
| --- | --- | --- |
| `organization(name, url)` | `Organization` | `logo`, `sameAs` |
| `website(name, url)` | `WebSite` | |
| `person(name)` | `Person` | `url`, `jobTitle` |
| `article(headline)` | `Article` | `image`, `datePublished`, `dateModified`, `author` |
| `product(name)` | `Product` | `image`, `description`, `sku`, `brand`, `offers` |
| `offer(price, currency)` | `Offer` | `availability`, `url` |
| `rating(value, reviews)` | `AggregateRating` | |
| `local_business(name)` | `LocalBusiness` | `address`, `telephone`, `openingHours` |
| `postal_address(street, postcode, city, country)` | `PostalAddress` | |
| `event(name, start)` | `Event` | `endDate`, `location`, `offers` |
| `breadcrumbs([(name, url), …])` | `BreadcrumbList` | |
| `faq([(question, answer), …])` | `FAQPage` | |

`breadcrumbs` and `faq` write the nesting that is tedious by hand:

```rust
json_ld::breadcrumbs([
    ("Start", "https://shop.example/"),
    ("Brot", "https://shop.example/brot"),
    ("Sauerteig", "https://shop.example/brot/sauerteig"),
]);

json_ld::faq([
    ("Liefert ihr ins Ausland?", "Ja, in ganz Europa."),
    ("Ist das Brot vegan?", "Ja."),
]);
```

More specific types take the same properties: `Thing::new("Bakery")` for a local business, `Thing::new("NewsArticle")` for an article.

### Several things on one page

`graph` writes them as one script. Give a thing an `id`, and others can refer to it instead of repeating it:

```rust
use serde_json::json;

let page = json_ld::graph([
    json_ld::organization("Muster AG", "https://muster.example")
        .id("https://muster.example/#organization"),
    json_ld::article("Unser neues Brot")
        .set("publisher", json!({ "@id": "https://muster.example/#organization" })),
    json_ld::breadcrumbs([("Start", "https://muster.example/"), ("Blog", "https://muster.example/blog")]),
]);
```

### Putting it into the page

| Method | Gives | For |
| --- | --- | --- |
| `to_script()` | the whole `<script>` element | a template that writes the head. Output it without escaping. |
| `to_html_safe_json()` | the JSON inside of it | a page that writes the element itself, such as a React component |
| `to_json()` | plain JSON | an API's answer. **Not** for HTML. |
| `to_value()` | a `serde_json::Value` | working with the data in Rust. **Not** for HTML, not even through `JSON.stringify`. |

With Inertia and React, pass `to_html_safe_json()` as a text prop and write the element in the page's head:

```tsx
<script type="application/ld+json" dangerouslySetInnerHTML={{ __html: jsonLd }} />
```

**The output is safe whatever the values hold.** HTML ends a script at the first `</script`, so a product that someone named `</script><script>alert(1)</script>` would run in your visitors' browsers if the JSON were written as it is. `to_script` and `to_html_safe_json` write `<`, `>`, and `&` as JSON escapes, which every reader of JSON turns back.

## Checking the result

Search engines have their own rules about which properties a thing needs before they show it. Check a page with Google's [Rich Results Test](https://search.google.com/test/rich-results) and the [Schema Markup Validator](https://validator.schema.org).

Two rules to know before you start:

- **Describe what is on the page.** Structured data for content a visitor can't see is against the search engines' guidelines.
- **Properties are written in the order of the alphabet**, not in the order you set them. Readers of JSON-LD don't care.

## AI agents

The repository ships an [agent skill](skills/json-ld/SKILL.md) that tells coding agents how to use this package. Copy `skills/json-ld` into your application's `.agents/skills/` directory.

The package has no service provider and no tools of its own: it is a plain library, and an agent that writes code with it needs nothing else.

## License

JSON-LD for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).

# JSON-LD for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/json-ld-for-laravel-rust.svg)](https://crates.io/crates/json-ld-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/json-ld-for-laravel-rust)](https://docs.rs/json-ld-for-laravel-rust)
[![tests](https://github.com/swissrust/json-ld-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/json-ld-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Writes [JSON-LD](https://json-ld.org) structured data for your pages.

Structured data tells search engines what a page is about in a form they don't have to guess: this is a product, it costs this much, it has these ratings. They reward it with results that show prices, stars, breadcrumbs, and answers.

A bakery's shop has a page for its sourdough bread. Without structured data, the search result is a title and two lines of text. With it, the result can show CHF 7.50, in stock, and 4.8 stars from 127 reviews. You describe the product:

```rust
let product = json_ld::product("Sauerteigbrot")
    .set("image", "https://shop.example/brot.jpg")
    .set("aggregateRating", json_ld::rating(4.8, 127))
    .set("offers", json_ld::offer(7.5, "CHF").set("availability", json_ld::IN_STOCK));

product.to_script()
```

And get the element for the page's head:

```html
<script type="application/ld+json">{"name":"Sauerteigbrot","image":"https://shop.example/brot.jpg","aggregateRating":{"ratingValue":4.8,"reviewCount":127,"@type":"AggregateRating"},"offers":{"price":"7.50","priceCurrency":"CHF","availability":"https://schema.org/InStock","@type":"Offer"},"@type":"Product","@context":"https://schema.org"}</script>
```

Written by hand, the same script is a `json!` and a line in a template, and three things go wrong sooner or later:

- **A value ends the script.** A product someone named `</script><script>alert(1)</script>` runs in your visitors' browsers. Here `<`, `>`, and `&` are written as JSON escapes.
- **A missing value is an error.** A product without a description gets `"description": ""`, which search engines report. Here empty values are left out.
- **The shapes are fiddly.** A price is text with two decimals, a breadcrumb is a numbered list of `ListItem`s, a question holds an `Answer`. Here `offer`, `breadcrumbs`, and `faq` write them.

This package writes structured data for your own pages. Three packages work with what pages say about themselves. Which one fits which need:

| You want to | Use |
| --- | --- |
| show a link someone pasted with its title, description, and image | [Open Graph for Laravel Rust](https://github.com/swissrust/open-graph-for-laravel-rust) |
| read what another page says it is, such as a product's price or an article's author | [JSON-LD Reader for Laravel Rust](https://github.com/swissrust/json-ld-reader-for-laravel-rust) |
| tell search engines what your own page is, such as a product with its price and rating | [JSON-LD for Laravel Rust](https://github.com/swissrust/json-ld-for-laravel-rust) |
| write the title, description, and Open Graph tags of your own pages | the framework's `laravel::head` |

The framework writes structured data too. `Head::new().schema(..)` from `laravel::head`, passed to `head::merge`, adds a JSON-LD script to the head that the framework renders. It has builders for products, offers, articles, breadcrumbs, and FAQs, and it escapes the script the same way. For a product or an article on such a page, it is enough. This package adds:

- **The script or the JSON as a value of your own** (`to_script`, `to_html_safe_json`, `to_json`, `to_value`), for a page whose head the framework doesn't render, an email, or an API.
- **Several things in one [`@graph`](#several-things-on-one-page)** that refer to each other by `@id`.
- **Empty values that are left out.** The framework refuses a schema with an empty value: an error in debug mode, and no schema at all in production.
- **Starters the framework doesn't have**: `rating`, `event`, `local_business`, and `postal_address`.
- **No dependency on the framework.** It works in any Rust program.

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

recipe.to_json()
```

```json
{"name":"Sauerteigbrot","prepTime":"PT30M","recipeIngredient":["Mehl","Wasser","Salz"],"author":{"name":"Anna Muster","@type":"Person"},"@type":"Recipe","@context":"https://schema.org"}
```

Only the outermost thing has an `@context`. A nested thing has its parent's.

**Empty values are left out.** Search engines report an empty property as an error, so `set` skips empty text and empty lists, and `set_some` skips `None`. A value that may be missing needs no `if` around it:

```rust
json_ld::product(&product.name)
    .set("description", product.description.as_str()) // left out when empty
    .set_some("sku", product.sku.as_deref())          // left out when None
    .set_some(
        "aggregateRating",                            // left out before the first review
        product.rating.map(|stars| json_ld::rating(stars, product.reviews)),
    )
```

A product with no description, no SKU, and no rating is written as `{"name":"Sauerteigbrot","@type":"Product","@context":"https://schema.org"}`.

Text is passed as `&str` or `String`. A `&String` doesn't compile, so write `.as_str()` or `.clone()`.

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

`offer` writes the price as text with two decimals, so `json_ld::offer(7.5, "CHF")` is `"price":"7.50"`. Its `availability` is one of `json_ld::IN_STOCK`, `json_ld::OUT_OF_STOCK`, and `json_ld::PRE_ORDER`. `rating` is on a scale of 1 to 5.

`breadcrumbs` and `faq` write the nesting that is tedious by hand:

```rust
json_ld::breadcrumbs([
    ("Start", "https://shop.example/"),
    ("Brot", "https://shop.example/brot"),
]);

json_ld::faq([
    ("Liefert ihr ins Ausland?", "Ja, in ganz Europa."),
    ("Ist das Brot vegan?", "Ja."),
]);
```

The first one is this, with the positions counted for you. It is one line, wrapped here to be read:

```json
{"itemListElement":[
  {"position":1,"name":"Start","item":"https://shop.example/","@type":"ListItem"},
  {"position":2,"name":"Brot","item":"https://shop.example/brot","@type":"ListItem"}],
 "@type":"BreadcrumbList","@context":"https://schema.org"}
```

Both take any list of pairs, so they are written from your own data as well: `json_ld::faq(questions.iter().map(|entry| (&entry.question, &entry.answer)))`.

More specific types take the same properties: `Thing::new("Bakery")` for a local business, `Thing::new("NewsArticle")` for an article.

```rust
Thing::new("Bakery")
    .set("name", "Bäckerei Muster")
    .set("address", json_ld::postal_address("Bahnhofstrasse 1", "8001", "Zürich", "CH"))
    .set("telephone", "+41 44 000 00 00")
    .set("openingHours", vec!["Mo-Fr 06:30-18:30", "Sa 07:00-16:00"]);
```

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

`page.to_script()` is one element, whose JSON has the context once and the things in an `@graph`. Wrapped to be read, and with the breadcrumbs shortened:

```json
{"@context":"https://schema.org","@graph":[
  {"name":"Muster AG","url":"https://muster.example","@id":"https://muster.example/#organization","@type":"Organization"},
  {"headline":"Unser neues Brot","publisher":{"@id":"https://muster.example/#organization"},"@type":"Article"},
  {"itemListElement":[…],"@type":"BreadcrumbList"}]}
```

### Putting it into the page

| Method | Gives | For |
| --- | --- | --- |
| `to_script()` | the whole `<script>` element | a template that writes the head. Output it without escaping. |
| `to_html_safe_json()` | the JSON inside of it | a page that writes the element itself, such as a React component |
| `to_json()` | plain JSON | an API's answer. **Not** for HTML. |
| `to_value()` | a `serde_json::Value` | working with the data in Rust. **Not** for HTML, not even through `JSON.stringify`. |

In a view, pass the script as markup that is not escaped again, and write `{{ structured_data }}` into the layout's `<head>`:

```rust
use laravel::prelude::*;
use laravel::view::{Html, View};

use crate::models::Product;

pub async fn show(product: Product) -> View {
    let structured_data = json_ld::product(&product.name)
        .set("offers", json_ld::offer(product.price, "CHF").set("availability", json_ld::IN_STOCK))
        .to_script();

    view("products.show", data! { product }).with_html("structured_data", Html::raw(structured_data))
}
```

With Inertia and React, pass `to_html_safe_json()` of the thing as a text prop, such as `props! { product, jsonLd => thing.to_html_safe_json() }`, and write the element in the page's head:

```tsx
<script type="application/ld+json" dangerouslySetInnerHTML={{ __html: jsonLd }} />
```

**The output is safe whatever the values hold.** HTML ends a script at the first `</script`, so a product that someone named `</script><script>alert(1)</script>` would run in your visitors' browsers if the JSON were written as it is. `to_script` and `to_html_safe_json` write `<`, `>`, and `&` as JSON escapes, which every reader of JSON turns back.

## Checking the result

Search engines have their own rules about which properties a thing needs before they show it. Check a page with Google's [Rich Results Test](https://search.google.com/test/rich-results) and the [Schema Markup Validator](https://validator.schema.org).

Two rules to know before you start:

- **Describe what is on the page.** Structured data for content a visitor can't see is against the search engines' guidelines.
- **Don't rely on the order of the properties.** In a Laravel for Rust application they are written in the order you set them, with `@type` and `@context` last, as in the examples here. The framework turns on `serde_json`'s `preserve_order` feature, and Cargo turns it on for every crate of the application. In a program where no crate does, they are written in the order of the alphabet. Readers of JSON-LD don't care.

## AI agents

The repository ships an [agent skill](skills/json-ld/SKILL.md) that tells coding agents how to use this package. Copy `skills/json-ld` into your application's `.agents/skills/` directory.

The package has no service provider and no tools of its own: it is a plain library, and an agent that writes code with it needs nothing else.

## License

JSON-LD for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md).

//! Writes [JSON-LD](https://json-ld.org) structured data for your pages.
//!
//! Structured data tells search engines what a page is about in a form they don't have to
//! guess: this is a product, it costs this much, it has these ratings. They reward it with
//! results that show prices, stars, breadcrumbs, and answers.
//!
//! ```
//! let product = json_ld::product("Sourdough starter")
//!     .set("image", "https://shop.example/starter.jpg")
//!     .set("offers", json_ld::offer(12.5, "CHF").set("availability", json_ld::IN_STOCK));
//!
//! let html = product.to_script();
//!
//! assert!(html.starts_with(r#"<script type="application/ld+json">"#));
//! ```
//!
//! Put the script into the page's head. The functions in this crate start the things search
//! engines ask for most, with the properties they require, and the fiddly ones written for you:
//! [`breadcrumbs`] and [`faq`]. Everything else in the [schema.org](https://schema.org)
//! vocabulary is a [`Thing::new`] away.
//!
//! The output is safe to put into a page whatever the values hold: a product named
//! `</script>` doesn't end the script.
//!
//! The crate works in any Rust program. It is part of the packages for
//! [Laravel for Rust](https://github.com/laravel/rust-framework).

#![warn(missing_docs)]

mod common;
mod thing;

pub use common::{
    IN_STOCK, OUT_OF_STOCK, PRE_ORDER, article, breadcrumbs, event, faq, local_business, offer,
    organization, person, postal_address, product, rating, website,
};
pub use thing::{Graph, Thing, graph};

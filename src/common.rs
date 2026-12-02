//! The things search engines ask for most, started with the properties they require.

use crate::thing::Thing;

/// An offer's `availability` when the product can be bought now.
pub const IN_STOCK: &str = "https://schema.org/InStock";
/// An offer's `availability` when the product is sold out.
pub const OUT_OF_STOCK: &str = "https://schema.org/OutOfStock";
/// An offer's `availability` when the product can be ordered before it is released.
pub const PRE_ORDER: &str = "https://schema.org/PreOrder";

/// An organization, such as a company. Add `logo` and `sameAs`, the addresses of its profiles
/// elsewhere.
pub fn organization(name: &str, url: &str) -> Thing {
    Thing::new("Organization").set("name", name).set("url", url)
}

/// The website as a whole, for its home page.
pub fn website(name: &str, url: &str) -> Thing {
    Thing::new("WebSite").set("name", name).set("url", url)
}

/// A person, such as an article's author.
pub fn person(name: &str) -> Thing {
    Thing::new("Person").set("name", name)
}

/// An article. Add `image`, `datePublished`, `dateModified`, and `author`. For news and blog
/// posts, [`Thing::new`] with `NewsArticle` or `BlogPosting` takes the same properties.
pub fn article(headline: &str) -> Thing {
    Thing::new("Article").set("headline", headline)
}

/// A product. Add `image`, `description`, `sku`, `brand`, and `offers` with an [`offer`].
pub fn product(name: &str) -> Thing {
    Thing::new("Product").set("name", name)
}

/// What a product costs. The currency is its ISO 4217 code, such as `CHF`. Add `availability`
/// with [`IN_STOCK`] or one of its siblings, and `url`.
///
/// ```
/// let offer = json_ld::offer(12.5, "CHF");
///
/// assert_eq!(offer.to_value()["price"], "12.50");
/// ```
pub fn offer(price: f64, currency: &str) -> Thing {
    // Written as text with two decimals, as search engines' guidelines show prices, and so that
    // 12.5 isn't read as 12.5 hundred somewhere.
    Thing::new("Offer")
        .set("price", format!("{price:.2}"))
        .set("priceCurrency", currency)
}

/// The rating a product or a business has from its reviews, on a scale of 1 to 5.
pub fn rating(value: f64, reviews: u64) -> Thing {
    Thing::new("AggregateRating")
        .set("ratingValue", value)
        .set("reviewCount", reviews)
}

/// A business with a place people visit. Add `address` with a [`postal_address`], `telephone`,
/// `openingHours`, and `geo`. More specific types, such as `Bakery` or `Dentist`, take the same
/// properties with [`Thing::new`].
pub fn local_business(name: &str) -> Thing {
    Thing::new("LocalBusiness").set("name", name)
}

/// A postal address. The country is its ISO 3166-1 code, such as `CH`.
pub fn postal_address(street: &str, postcode: &str, city: &str, country: &str) -> Thing {
    Thing::new("PostalAddress")
        .set("streetAddress", street)
        .set("postalCode", postcode)
        .set("addressLocality", city)
        .set("addressCountry", country)
}

/// An event. `start` is an ISO 8601 date, with or without a time, such as
/// `2027-03-14T19:30:00+01:00`. Add `endDate`, `location`, and `offers`.
pub fn event(name: &str, start: &str) -> Thing {
    Thing::new("Event")
        .set("name", name)
        .set("startDate", start)
}

/// The path from the home page to this page, as names and addresses, the home page first.
/// Search engines show it in place of the page's address.
///
/// ```
/// let trail = json_ld::breadcrumbs([
///     ("Home", "https://shop.example/"),
///     ("Bread", "https://shop.example/bread"),
///     ("Sourdough", "https://shop.example/bread/sourdough"),
/// ]);
///
/// assert_eq!(trail.to_value()["itemListElement"][1]["position"], 2);
/// ```
pub fn breadcrumbs<N: AsRef<str>, U: AsRef<str>>(trail: impl IntoIterator<Item = (N, U)>) -> Thing {
    let items: Vec<Thing> = trail
        .into_iter()
        .enumerate()
        .map(|(index, (name, url))| {
            Thing::new("ListItem")
                .set("position", index + 1)
                .set("name", name.as_ref())
                .set("item", url.as_ref())
        })
        .collect();

    Thing::new("BreadcrumbList").set("itemListElement", items)
}

/// Questions and their answers, for a page of frequently asked questions. An answer may hold
/// simple HTML, such as links and lists.
///
/// ```
/// let questions = json_ld::faq([("Do you ship abroad?", "Yes, to all of Europe.")]);
///
/// assert_eq!(
///     questions.to_value()["mainEntity"][0]["acceptedAnswer"]["text"],
///     "Yes, to all of Europe.",
/// );
/// ```
pub fn faq<Q: AsRef<str>, A: AsRef<str>>(questions: impl IntoIterator<Item = (Q, A)>) -> Thing {
    let questions: Vec<Thing> = questions
        .into_iter()
        .map(|(question, answer)| {
            Thing::new("Question").set("name", question.as_ref()).set(
                "acceptedAnswer",
                Thing::new("Answer").set("text", answer.as_ref()),
            )
        })
        .collect();

    Thing::new("FAQPage").set("mainEntity", questions)
}

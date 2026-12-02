use json_ld::{IN_STOCK, Thing};
use serde_json::json;

#[test]
fn a_product_is_written_as_search_engines_read_it() {
    let product = json_ld::product("Sauerteigbrot")
        .set(
            "image",
            vec![
                "https://shop.example/brot-1.jpg",
                "https://shop.example/brot-2.jpg",
            ],
        )
        .set("sku", "4217")
        .set("brand", Thing::new("Brand").set("name", "Muster"))
        .set("aggregateRating", json_ld::rating(4.8, 127))
        .set(
            "offers",
            json_ld::offer(7.5, "CHF")
                .set("availability", IN_STOCK)
                .set("url", "https://shop.example/brot"),
        );

    assert_eq!(
        product.to_value(),
        json!({
            "@context": "https://schema.org",
            "@type": "Product",
            "name": "Sauerteigbrot",
            "image": ["https://shop.example/brot-1.jpg", "https://shop.example/brot-2.jpg"],
            "sku": "4217",
            "brand": { "@type": "Brand", "name": "Muster" },
            "aggregateRating": { "@type": "AggregateRating", "ratingValue": 4.8, "reviewCount": 127 },
            "offers": {
                "@type": "Offer",
                "price": "7.50",
                "priceCurrency": "CHF",
                "availability": "https://schema.org/InStock",
                "url": "https://shop.example/brot",
            },
        })
    );
}

#[test]
fn breadcrumbs_are_numbered_from_the_home_page() {
    let trail = json_ld::breadcrumbs([
        ("Start", "https://shop.example/"),
        ("Brot", "https://shop.example/brot"),
    ]);

    assert_eq!(
        trail.to_value(),
        json!({
            "@context": "https://schema.org",
            "@type": "BreadcrumbList",
            "itemListElement": [
                { "@type": "ListItem", "position": 1, "name": "Start", "item": "https://shop.example/" },
                { "@type": "ListItem", "position": 2, "name": "Brot", "item": "https://shop.example/brot" },
            ],
        })
    );
}

#[test]
fn questions_have_their_answers() {
    let questions = json_ld::faq(vec![
        (
            "Liefert ihr ins Ausland?".to_owned(),
            "Ja, in ganz Europa.".to_owned(),
        ),
        ("Ist das Brot vegan?".to_owned(), "Ja.".to_owned()),
    ]);
    let value = questions.to_value();

    assert_eq!(value["@type"], "FAQPage");
    assert_eq!(value["mainEntity"][1]["@type"], "Question");
    assert_eq!(value["mainEntity"][1]["name"], "Ist das Brot vegan?");
    assert_eq!(
        value["mainEntity"][1]["acceptedAnswer"],
        json!({ "@type": "Answer", "text": "Ja." })
    );
}

#[test]
fn a_business_has_its_address() {
    let bakery = Thing::new("Bakery")
        .set("name", "Bäckerei Muster")
        .set(
            "address",
            json_ld::postal_address("Bahnhofstrasse 1", "8001", "Zürich", "CH"),
        )
        .set("telephone", "+41 44 000 00 00");

    assert_eq!(bakery.to_value()["address"]["addressLocality"], "Zürich");
    assert_eq!(bakery.to_value()["address"]["@type"], "PostalAddress");
}

#[test]
fn several_things_share_one_script() {
    let organization = json_ld::organization("Muster AG", "https://muster.example")
        .id("https://muster.example/#organization");
    let page = json_ld::graph([
        organization,
        json_ld::website("Muster", "https://muster.example").set(
            "publisher",
            json!({ "@id": "https://muster.example/#organization" }),
        ),
        json_ld::article("Unser neues Brot")
            .set("datePublished", "2026-12-02")
            .set("author", json_ld::person("Anna Muster")),
        json_ld::event("Brotmarkt", "2027-03-14T09:00:00+01:00"),
        json_ld::local_business("Bäckerei Muster"),
    ]);
    let value = page.to_value();

    assert_eq!(value["@context"], "https://schema.org");
    assert_eq!(value["@graph"].as_array().map(Vec::len), Some(5));
    assert!(value["@graph"][0].get("@context").is_none());
    assert_eq!(
        value["@graph"][1]["publisher"]["@id"],
        "https://muster.example/#organization"
    );

    let script = page.to_script();
    assert!(script.starts_with(r#"<script type="application/ld+json">{"#));
    assert!(script.ends_with("}</script>"));
    assert_eq!(page.to_json(), value.to_string());
}

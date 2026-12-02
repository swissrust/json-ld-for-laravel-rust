# Changelog

All notable changes to this package are documented here. The package follows [semantic versioning](https://semver.org).

## 1.0.1

A security fix from an audit of the package, and the first version numbered as stable.

- The agent skill told agents to pass `to_value()` to an Inertia page, which isn't escaped for HTML: written into a script tag with `JSON.stringify`, a value holding `</script>` ran as a script in visitors' browsers. The skill and the README now name `to_html_safe_json()` for it, and say what `to_value()` and `to_json()` are not for.

## 0.1.0

- An agent skill in `skills/json-ld`.
- The first version: `Thing` to describe anything in the schema.org vocabulary, `graph` for several things in one script, output that is safe to put into a page, and starters for the common things: `organization`, `website`, `person`, `article`, `product`, `offer`, `rating`, `local_business`, `postal_address`, `event`, `breadcrumbs`, and `faq`.

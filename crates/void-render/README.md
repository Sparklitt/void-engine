# void-render

Renders a page of the IR, read from its S-expressions, to HTML. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-render --example render`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E14 | A native tool and our interpreter disagree | The full check fails, showing the first differing byte offset | `each_page_is_the_bytes_guile_wrote` |
| E48 | A route is linked from a page in a locale other than the source | The path is the route's under `/<tag>`, in links and route props alike; the source locale links at the root | `a_link_goes_to_the_route_in_the_page_locale` |
| E116 | A target given no words writes the site anyway (ids or empty text in place of words) | The suite fails it (`Failure::SilentMessage`); a target refuses with `Fault::UnknownMessage` | `the_html_target_passes_the_suite` |
| E122 | A form's action or a fetch names an endpoint `config.endpoints` lacks | `BehaviourError::UnknownEndpoint`; the renderer refuses it too (`RenderError::UnknownEndpoint`) | `bad_behaviour_is_refused_by_kind` |
| E124 | A message takes a data field outside a template slot, or a field marker is broken | `BehaviourError::FieldOutsideTemplate`; the renderer refuses a marker it meets elsewhere (`RenderError::Field`) | `bad_behaviour_is_refused_by_kind` |
| E127 | A visitor without JavaScript, or who asked for reduced motion | Links are `<a href>`, forms post to their endpoint, nothing starts hidden; the runtime animates nothing | `the_page_works_without_the_runtime` |
| E128 | A text field without a ref (its field name), or a text field's contract with slots | `BehaviourError::Unnamed` or `Childless`; the renderer refuses them too | `bad_behaviour_is_refused_by_kind` |
| E129 | An element whose tag does not say its contract's role (a `div` for a banner) | `role` is written whenever it is not the element's implicit role, and never repeats it | `each_element_says_its_role` |
| E131 | A heading without a level (WAI-ARIA 1.2 requires `aria-level` on the heading role), level zero, or a level on another role | The schema asks a heading's contract for `level`, 1 to `components.heading_levels`, and refuses it elsewhere; the core refuses the rest (`BehaviourError::Level` naming the kind); the renderers write `aria-level` | `a_heading_says_its_level` |

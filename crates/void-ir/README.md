# void-ir

A site generator's model: the whole site as one document, pure data. Pure: no I/O, clock, randomness or environment.

Example: `cargo run -p void-ir --example ir`.

## Edge cases

| # | Case | Expected | Test |
|---|---|---|---|
| E23 | A profile lists no personality a component has | The build fails naming the component and the profile; no silent default | `a_profile_the_component_cannot_meet_fails_naming_both` |
| E28 | A ratio not in lowest terms, with a zero part, a sign or a decimal point | Refused with `RatioError`; one value has one spelling | `ratios` |
| E29 | An id with an uppercase letter, a space, a leading digit or a non-ASCII letter | Refused with `IdError` naming the byte offset | `ids` |
| E101 | A component's kind has no contract, on a page, in an implementation, or among the kinds a contract's slot accepts | The build stops with `BuildError::Contract(UnknownKind)` naming the place and the kind | `a_kind_without_a_contract_is_refused` |
| E102 | An instance sets a prop its contract lacks | `ContractError::UnknownProp` naming the place, the kind and the prop | `props_follow_the_contract` |
| E103 | An instance lacks a prop its contract requires | `ContractError::MissingProp` naming the place, the kind and the prop | `props_follow_the_contract` |
| E104 | A prop holds another kind than its contract says (a number for a message) | `ContractError::WrongKind` with both kinds | `props_follow_the_contract` |
| E105 | Content for a slot the contract lacks: a named slot, `children` where the contract takes none, or a named slot called `children` | `ContractError::UnknownSlot` naming the slot; the CUE schema refuses `slots.children` too | `an_unknown_slot_is_refused` |
| E106 | A slot the contract requires is empty | `ContractError::MissingSlot` naming the slot | `a_required_slot_must_be_filled` |
| E107 | A slot holds a kind it does not accept, or words when it takes none | `ContractError::Refused` naming the slot and the kind (none for words) | `a_slot_refuses_what_it_does_not_accept` |
| E117 | A contract's role lacks what makes it work: a link no required `to` route, a form no required `action` endpoint | `BehaviourError::RoleNeeds` naming the kind, the prop and its kind; the build stops with `BuildError::Behaviour` | `a_role_needs_its_props` |
| E118 | An instance handles an event its contract does not emit | `BehaviourError::UnknownEvent` naming the page, the kind and the event | `actions_name_what_the_page_has` |
| E119 | An action names a ref the page lacks, or a state the ref's contract lacks | `BehaviourError::UnknownRef` naming the page, the ref and the state | `actions_name_what_the_page_has` |
| E120 | Two components of one page share a ref | `BehaviourError::RepeatedRef` naming the page and the ref | `refs_name_one_component` |
| E121 | An action navigates to a page without a route | `BehaviourError::UnknownRoute` naming the page and the target | `actions_fit_their_targets` |
| E122 | A form's action or a fetch names an endpoint `config.endpoints` lacks | `BehaviourError::UnknownEndpoint`; the renderer refuses it too (`RenderError::UnknownEndpoint`) | `actions_fit_their_targets` |
| E123 | An action's ref has the wrong role: validate or submit what is no form, fill what is no list with a template | `BehaviourError::WrongTarget` naming the page and the ref | `actions_fit_their_targets` |
| E124 | A message takes a data field outside a template slot, or a field marker is broken | `BehaviourError::FieldOutsideTemplate`; the renderer refuses a marker it meets elsewhere (`RenderError::Field`) | `data_fields_only_in_templates` |
| E128 | A text field without a ref (its field name), or a text field's contract with slots | `BehaviourError::Unnamed` or `Childless`; the renderer refuses them too | `a_role_needs_its_props`, `refs_name_one_component` |
| E130 | A list's slot accepts any kind, or a kind whose role is no list item | `BehaviourError::ListItems` naming the kind | `a_role_needs_its_props` |
| E131 | A heading without a level (WAI-ARIA 1.2 requires `aria-level` on the heading role), level zero, or a level on another role | The schema asks a heading's contract for `level`, 1 to `components.heading_levels`, and refuses it elsewhere; the core refuses the rest (`BehaviourError::Level` naming the kind); the renderers write `aria-level` | `a_heading_has_a_level` |
| E145 | Money in a locale: grouping, the decimal mark, the symbol's place and the space before it (en `€25,869.80`, es `25.869,80 €` with a no-break space, ja `￥25,870`; es leaves four whole digits ungrouped, `1234,50 €`) | Written from the locale's `money` (CLDR 48's currency format) by integers only; the expected strings are CLDR 48's, read through ICU 78.2's `Intl.NumberFormat` | `amounts_read_as_cldr_writes_them` |
| E146 | Zero and negative money (CLDR 48: en `€0.00`, `-€25,869.80`; es `0,00 €`, `-25.869,80 €`; ja `￥0`, `-￥25,870`), and `i64::MIN` | Zero keeps its minor digits; the minus goes before the whole pattern; the extremes do not overflow | `zero_and_negative_amounts` |
| E147 | A list with a view | Filled with the template once per item, each data field the item's value; the view is gone from what the targets get, the template stays | `a_view_fills_its_list` |
| E148 | Filters, a sort, ties, an empty collection | Items equal on every filter are kept; the sort orders by a whole number or money, ties in the file's order; no items is an empty list | `filters_and_sorts` |
| E149 | A view with a page size | Pages `<page>-<n>` at `<path><n>/` after the page, each with links to the pages before and after; one page of items adds none | `a_paged_view_adds_pages` |
| E150 | Items with different fields, a data field in an item, more than `budgets.collection_items` | `CollectionError::Item` naming the item, `TooMany` | `data_that_does_not_fit_is_refused` |
| E151 | An unknown collection, a field the items lack, a sort on words or on two currencies, a view on no list | `CollectionError::Unknown`, `Field`, `Sort`, `NotAList` | `a_view_that_cannot_be_shown_is_refused` |
| E152 | A page size of zero, a size without a pager or the reverse, two paged views on a page, a page without a route, an added page that exists | `CollectionError::Paging` naming the page, `Taken` naming the page it would add | `paging_that_cannot_work_is_refused` |
| V3 | A site's JSON, a ratio, a colour or an id with random edits | Read or refused, never a panic; what is read is written back the same | `any_site_json_is_read_or_refused`, `values_read_back_as_written` |

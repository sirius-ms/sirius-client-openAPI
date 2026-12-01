# SearchableField

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** | Name of the field to be used in search queries, e.g. <code>ionMass:[300 TO 400]</code>.  Nested fields are addressed with dot notation. Dynamic, map-like fields are reported as concrete,  directly usable field names - one entry per key currently present in the project index - rather  than a wildcard template, e.g. <code>tags.&lt;tagName&gt;</code>, an element symbol in  <code>...molecularFormula.&lt;element&gt;</code>, or a database id in  <code>topAnnotations.matchedDatabases.&lt;dbId&gt;</code>. | 
**field_type** | [**models::SearchableFieldType**](SearchableFieldType.md) |  | 
**full_text_search** | Option<**bool**> | If true, the field content is split into words and can be searched word by word (full text search).  If false, TEXT fields only match as exact terms (though wildcards and regex are still possible). | [optional]
**sortable** | Option<**bool**> | If true, search results can be sorted by this field. | [optional]
**default_search_field** | Option<**bool**> | If true, this field is searched when a query term does not specify a field name. | [optional]
**possible_values** | Option<**Vec<String>**> | The values this field can take, exactly as they are indexed, or null if the field accepts free text.  <p>  Reported for ENUM and BOOLEAN fields, for TEXT fields that hold a closed vocabulary (the compound class  ontologies), and for fields whose values are project state: a tag restricted by its definition, or the  adducts detected in this project. Searchable fields are described per project, so the latter are the  values actually present in it rather than everything that could ever occur.  <p>  Note that the indexed value is not always the notation you would expect: an adduct is indexed as  '[M + H]+', with spaces. Use the values as offered rather than constructing them. | [optional]
**description** | Option<**String**> | Optional human-readable description of the field content, as shown in the API documentation.  Plain text suitable for direct display (e.g. tooltips); deliberate paragraph breaks are newlines. | [optional]
**significant_suffix_length** | **i32** | How many trailing dot-separated segments of the field name carry its meaning, for compact  display. <code>1</code> for a normal field (show the terminal segment, e.g. <code>lipid</code>); <code>2</code>  for a dynamic map key (show field + key, e.g. <code>matchedDatabases.GNPS</code>,  <code>qualities.PEAK_QUALITY</code>, <code>tags.pfas</code>); larger for multi-segment keys. Clients may  show the last <code>significantSuffixLength</code> name segments as a short label; the full field name  always stays authoritative for queries. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



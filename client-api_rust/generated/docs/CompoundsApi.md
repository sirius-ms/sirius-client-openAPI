# \CompoundsApi

All URIs are relative to *http://localhost:8080*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_compounds**](CompoundsApi.md#add_compounds) | **POST** /api/projects/{projectId}/compounds | Import compounds and their contained features.
[**delete_compound**](CompoundsApi.md#delete_compound) | **DELETE** /api/projects/{projectId}/compounds/{compoundId} | Delete compound (group of ion identities) with the given identifier (and the included features) from the  specified project-space.
[**get_compound**](CompoundsApi.md#get_compound) | **GET** /api/projects/{projectId}/compounds/{compoundId} | Get compound (group of ion identities) with the given identifier from the specified project-space.
[**get_compound_quant_table**](CompoundsApi.md#get_compound_quant_table) | **GET** /api/projects/{projectId}/compounds/quant-table | Returns the full quantification table of compounds
[**get_compounds**](CompoundsApi.md#get_compounds) | **GET** /api/projects/{projectId}/compounds | [DEPRECATED] List of all available compounds (group of ion identities) in the given project-space
[**get_compounds_page**](CompoundsApi.md#get_compounds_page) | **GET** /api/projects/{projectId}/compounds/page | Page of available compounds (group of ion identities) in the given project-space
[**get_compounds_searchable_fields**](CompoundsApi.md#get_compounds_searchable_fields) | **GET** /api/projects/{projectId}/compounds/searchable-fields | Get all fields that can be used in the searchQuery parameter of compound endpoints



## add_compounds

> Vec<models::Compound> add_compounds(project_id, compound_import, profile, opt_fields, opt_fields_features)
Import compounds and their contained features.

Import compounds and their contained features. Compounds and features must not exist in the project.  Otherwise, they will exist twice.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to import into. | [required] |
**compound_import** | [**Vec<models::CompoundImport>**](CompoundImport.md) | the compound data to be imported | [required] |
**profile** | Option<[**InstrumentProfile**](InstrumentProfile.md)> | profile describing the instrument used to measure the data. Used to merge spectra. |  |
**opt_fields** | Option<[**Vec<models::CompoundOptField>**](Models__CompoundOptField.md)> | set of optional fields to be included. Use 'none' to override defaults. |  |[default to ["none"]]
**opt_fields_features** | Option<[**Vec<models::AlignedFeatureOptField>**](Models__AlignedFeatureOptField.md)> | set of optional fields of the nested features to be included. Use 'none' to override defaults. |  |[default to ["none"]]

### Return type

[**Vec<models::Compound>**](Compound.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_compound

> delete_compound(project_id, compound_id)
Delete compound (group of ion identities) with the given identifier (and the included features) from the  specified project-space.

Delete compound (group of ion identities) with the given identifier (and the included features) from the  specified project-space.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to delete from. | [required] |
**compound_id** | **String** | identifier of the compound to delete. | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_compound

> models::Compound get_compound(project_id, compound_id, ms_data_search_prepared, opt_fields, opt_fields_features)
Get compound (group of ion identities) with the given identifier from the specified project-space.

Get compound (group of ion identities) with the given identifier from the specified project-space.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to read from. | [required] |
**compound_id** | **String** | identifier of the compound (group of ion identities) to access. | [required] |
**ms_data_search_prepared** | Option<**bool**> | Returns all fragment spectra in a preprocessed form as used for fast                             Cosine/Modified Cosine computation. Gives you spectra compatible with SpectralLibraryMatch                             peak assignments and reference spectra. |  |[default to false]
**opt_fields** | Option<[**Vec<models::CompoundOptField>**](Models__CompoundOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["none"]]
**opt_fields_features** | Option<[**Vec<models::AlignedFeatureOptField>**](Models__AlignedFeatureOptField.md)> |  |  |[default to ["none"]]

### Return type

[**models::Compound**](Compound.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_compound_quant_table

> models::QuantTable get_compound_quant_table(project_id, search_query, r#type, opt_fields)
Returns the full quantification table of compounds

Returns the full quantification table of compounds.  <p>  The quantification table contains the quantities of the compounds within all runs they are contained in.  Rows refer to compounds, columns to runs, both given as ids and names.  <p>  Compounds are not indexed yet, so the optional search query may only refer to the compound id, e.g.  <code>compoundId:1 OR compoundId:2</code> or <code>NOT compoundId:3</code>. Such a query is answered with the same  semantics the search index would apply. Any query referring to other fields is rejected. Omit the query to  quantify all compounds.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to read from. | [required] |
**search_query** | Option<**String**> | Optional query in lucene syntax selecting compounds by id. Omit this parameter to quantify all compounds. |  |
**r#type** | Option<[**QuantMeasure**](QuantMeasure.md)> | quantification type. |  |
**opt_fields** | Option<[**Vec<models::QuantTableOptField>**](Models__QuantTableOptField.md)> |  |  |[default to ["none"]]

### Return type

[**models::QuantTable**](QuantTable.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_compounds

> Vec<models::Compound> get_compounds(project_id, ms_data_search_prepared, opt_fields, opt_fields_features)
[DEPRECATED] List of all available compounds (group of ion identities) in the given project-space

[DEPRECATED] List of all available compounds (group of ion identities) in the given project-space.  <p>  [DEPRECATED] Use /compounds/page instead. Loading all compounds at once does not scale for large projects.  This endpoint will be removed in the next major version of this API.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to read from. | [required] |
**ms_data_search_prepared** | Option<**bool**> | Returns all fragment spectra in a preprocessed form as used for fast                             Cosine/Modified Cosine computation. Gives you spectra compatible with SpectralLibraryMatch                             peak assignments and reference spectra. |  |[default to false]
**opt_fields** | Option<[**Vec<models::CompoundOptField>**](Models__CompoundOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["none"]]
**opt_fields_features** | Option<[**Vec<models::AlignedFeatureOptField>**](Models__AlignedFeatureOptField.md)> |  |  |[default to ["none"]]

### Return type

[**Vec<models::Compound>**](Compound.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_compounds_page

> models::PagedModelCompound get_compounds_page(project_id, search_query, page, size, sort, ms_data_search_prepared, opt_fields, opt_fields_features)
Page of available compounds (group of ion identities) in the given project-space

Page of available compounds (group of ion identities) in the given project-space.   <h2>Supported filter syntax</h2>   <p>The filter string must contain one or more clauses. A clause is prefixed  by a field name.  </p>  <p>  Use the <code>searchable-fields</code> endpoint (getCompoundsSearchableFields) to list the fields that can be  searched - since compound-level indexing is not implemented yet, it currently returns an empty list  (nothing searchable). The syntax below describes how queries will work once compound search is supported;  tag based fields are prefixed with the namespace <code>tags.</code>.  Possible value types are <strong>text</strong>, <strong>integer</strong>, <strong>double</strong>,  <strong>boolean</strong>, <strong>date</strong>, or <strong>time</strong>.   <p>The format of the <strong>date</strong> type is <code>yyyy-MM-dd</code> and of the <strong>time</strong> type is <code>HH\\:mm\\:ss</code>.</p>   <p>A clause may be:</p>  <ul>      <li>a <strong>term</strong>: field name followed by a colon and the search term, e.g. <code>tags.MyTagA:sample</code></li>      <li>a <strong>phrase</strong>: field name followed by a colon and the search phrase in doublequotes, e.g. <code>tags.MyTagA:&quot;Some Text&quot;</code></li>      <li>a <strong>regular expression</strong>: field name followed by a colon and the regex in slashes, e.g. <code>tags.MyTagA:/[mb]oat/</code></li>      <li>a <strong>comparison</strong>: field name followed by a comparison operator and a value, e.g. <code>tags.MyTagB&lt;3</code></li>      <li>a <strong>range</strong>: field name followed by a colon and an open (indiced by <code>[ </code> and <code>] </code>) or (semi-)closed range (indiced by <code>{</code> and <code>}</code>), e.g. <code>tags.MyTagB:[* TO 3] </code></li>  </ul>   <p>Clauses may be <strong>grouped</strong> with brackets <code>( </code> and <code>) </code> and / or <strong>joined</strong> with <code>AND</code> or <code>OR </code> (or <code>&amp;&amp; </code> and <code>|| </code>)</p>   <h3>Example</h3>   <p>The syntax allows to build complex filter queries such as:</p>   <p><code>tags.city:&quot;new york&quot; AND tags.ATextTag:/[mb]oat/ AND tags.count:[1 TO *] OR tags.realNumberTag&lt;=3.2 OR tags.MyDateTag:2024-01-01 OR tags.MyDateTag:[2023-10-01 TO 2023-12-24] OR tags.MyDateTag&lt;2022-01-01 OR tags.time:12\\:00\\:00 OR tags.time:[12\\:00\\:00 TO 14\\:00\\:00] OR tags.time&lt;10\\:00\\:00 </code></p>  <p>  <strong>Note:</strong> compound-level indexing is not implemented yet, so this endpoint always reads from the  project database. Passing a non-empty <code>searchQuery</code> is therefore not supported and responds with  405 METHOD_NOT_ALLOWED. Omit the parameter to page over all compounds.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to read from. | [required] |
**search_query** | Option<**String**> | Optional search query in lucene syntax. Not yet supported for compounds; a non-empty                      query responds with 405 METHOD_NOT_ALLOWED. Omit this parameter to page over all compounds. |  |
**page** | Option<**i32**> | Zero-based page index (0..N) |  |[default to 0]
**size** | Option<**i32**> | The size of the page to be returned |  |[default to 20]
**sort** | Option<[**Vec<String>**](String.md)> | Sorting criteria in the format: property,(asc|desc). Default sort order is ascending. Multiple sort criteria are supported. |  |
**ms_data_search_prepared** | Option<**bool**> | Returns all fragment spectra in a preprocessed form as used for fast                             Cosine/Modified Cosine computation. Gives you spectra compatible with SpectralLibraryMatch                             peak assignments and reference spectra. |  |[default to false]
**opt_fields** | Option<[**Vec<models::CompoundOptField>**](Models__CompoundOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["none"]]
**opt_fields_features** | Option<[**Vec<models::AlignedFeatureOptField>**](Models__AlignedFeatureOptField.md)> |  |  |[default to ["none"]]

### Return type

[**models::PagedModelCompound**](PagedModelCompound.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_compounds_searchable_fields

> Vec<models::SearchableField> get_compounds_searchable_fields(project_id)
Get all fields that can be used in the searchQuery parameter of compound endpoints

Get all fields that can be used in the searchQuery parameter of compound endpoints.  <p>  An empty list means there are no searchable fields. Since compound-level indexing is not implemented yet,  this currently always returns an empty list; it will list the searchable compound fields once compound  search is supported.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project space to read the searchable compound fields from. | [required] |

### Return type

[**Vec<models::SearchableField>**](SearchableField.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


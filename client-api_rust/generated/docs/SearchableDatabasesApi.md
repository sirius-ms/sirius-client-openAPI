# \SearchableDatabasesApi

All URIs are relative to *http://localhost:8080*

Method | HTTP request | Description
------------- | ------------- | -------------
[**add_databases**](SearchableDatabasesApi.md#add_databases) | **POST** /api/databases | [DEPRECATED] This endpoint is based on local file paths and will likely be replaced in future versions of this API.
[**create_database**](SearchableDatabasesApi.md#create_database) | **POST** /api/databases/{databaseId} | Create a new, empty custom database
[**get_custom_databases**](SearchableDatabasesApi.md#get_custom_databases) | **GET** /api/databases/custom | List only the custom databases, that is the structure databases and spectral libraries the user has  created or added.
[**get_database**](SearchableDatabasesApi.md#get_database) | **GET** /api/databases/{databaseId} | Get a single searchable database by its id.
[**get_databases**](SearchableDatabasesApi.md#get_databases) | **GET** /api/databases | List all searchable databases, both the ones included in SIRIUS and the custom ones added by the user
[**get_included_databases**](SearchableDatabasesApi.md#get_included_databases) | **GET** /api/databases/included | List only the databases that ship with SIRIUS, such as PubChem and the bio databases.
[**import_into_database**](SearchableDatabasesApi.md#import_into_database) | **POST** /api/databases/{databaseId}/import/from-files | Start import of structure and spectra files into the specified database.
[**remove_database**](SearchableDatabasesApi.md#remove_database) | **DELETE** /api/databases/{databaseId} | Remove a custom database from this SIRIUS instance, and optionally delete it from disk
[**update_database**](SearchableDatabasesApi.md#update_database) | **PUT** /api/databases/{databaseId} | Change the settings of an existing custom database



## add_databases

> Vec<models::SearchableDatabase> add_databases(request_body)
[DEPRECATED] This endpoint is based on local file paths and will likely be replaced in future versions of this API.

Register existing custom database files with this SIRIUS instance, so that they become searchable.  <p>  Use this to make databases that already exist on disk available again, for example after reinstalling  SIRIUS or when sharing a database file with a colleague. The files are opened in place, not copied.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**request_body** | [**Vec<String>**](String.md) | local file paths of the database files (.siriusdb) to register. Each must exist,                         must not already be registered, and its name must not collide with an existing                         database. | [required] |

### Return type

[**Vec<models::SearchableDatabase>**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_database

> models::SearchableDatabase create_database(database_id, searchable_database_parameters)
Create a new, empty custom database

Create a new, empty custom database.  <p>  The new database is created on disk and registered with this SIRIUS instance, so it can immediately be  used as a search parameter and imported into via the import endpoint. It contains no structures and no  reference spectra until something is imported.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**database_id** | **String** | id of the new database. Must be URL-safe, that is letters, digits, '-' and '_' only,                     and must not be in use by another database. | [required] |
**searchable_database_parameters** | Option<[**SearchableDatabaseParameters**](SearchableDatabaseParameters.md)> | optional settings for the new database. If omitted, the database is created in the                     default custom database directory with default settings. Supply a location to place                     the database file elsewhere, a displayName for the user interface, and                     matchRtOfReferenceSpectra for in-house libraries whose retention times are comparable                     to the measured samples. |  |

### Return type

[**models::SearchableDatabase**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_custom_databases

> Vec<models::SearchableDatabase> get_custom_databases(include_stats, include_with_errors)
List only the custom databases, that is the structure databases and spectral libraries the user has  created or added.

List only the custom databases, that is the structure databases and spectral libraries the user has  created or added. These are the databases that can be modified and imported into.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**include_stats** | Option<**bool**> | if true, the number of structures, formulas and reference spectra is included                           per database. Slower, since the database files have to be read. |  |[default to false]
**include_with_errors** | Option<**bool**> | if true, databases that could not be loaded are listed as well, carrying the                           reason in their errorMessage field. |  |[default to false]

### Return type

[**Vec<models::SearchableDatabase>**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_database

> models::SearchableDatabase get_database(database_id, include_stats)
Get a single searchable database by its id.

Get a single searchable database by its id.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**database_id** | **String** | id of the database to retrieve, as reported by the listing endpoints. | [required] |
**include_stats** | Option<**bool**> | if true (the default here), the number of structures, formulas and reference spectra                      is included. |  |[default to true]

### Return type

[**models::SearchableDatabase**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_databases

> Vec<models::SearchableDatabase> get_databases(include_stats, include_with_errors)
List all searchable databases, both the ones included in SIRIUS and the custom ones added by the user

List all searchable databases, both the ones included in SIRIUS and the custom ones added by the user.  <p>  A searchable database provides structures and reference spectra (optional), and can be selected as a search  parameter for structure database search and spectral library search. Note that every imported spectral  library also acts as a structure database.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**include_stats** | Option<**bool**> | if true, the number of structures, formulas and reference spectra is included                            per database. Computing these counts touches the database files, so requesting                            them is noticeably slower than a plain listing. |  |[default to false]
**include_with_errors** | Option<**bool**> | if true, databases that could not be loaded are listed as well, carrying the                            reason in their errorMessage field. Use this to show a broken database to the                            user instead of silently hiding it. |  |[default to false]

### Return type

[**Vec<models::SearchableDatabase>**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_included_databases

> Vec<models::SearchableDatabase> get_included_databases(include_stats)
List only the databases that ship with SIRIUS, such as PubChem and the bio databases.

List only the databases that ship with SIRIUS, such as PubChem and the bio databases. These are  read-only: they cannot be imported into, modified or removed.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**include_stats** | Option<**bool**> | if true, the number of structures, formulas and reference spectra is included per                      database. Slower, since the database files have to be read. |  |[default to false]

### Return type

[**Vec<models::SearchableDatabase>**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## import_into_database

> models::SearchableDatabase import_into_database(database_id, input_files, buffer_size, bio_transformer_parameters)
Start import of structure and spectra files into the specified database.

Start import of structure and spectra files into the specified database.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**database_id** | **String** | id of the custom database to import into. Must exist. | [required] |
**input_files** | [**Vec<std::path::PathBuf>**](Std__path__PathBuf.md) | files to import into project | [required] |
**buffer_size** | Option<**i32**> | number of compounds to keep in memory before writing them to the                                  database. Raise it to speed up large imports on machines with enough RAM. |  |[default to 1000]
**bio_transformer_parameters** | Option<[**models::BioTransformerParameters**](BioTransformerParameters.md)> |  |  |

### Return type

[**models::SearchableDatabase**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: multipart/form-data
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## remove_database

> remove_database(database_id, delete)
Remove a custom database from this SIRIUS instance, and optionally delete it from disk

Remove a custom database from this SIRIUS instance, and optionally delete it from disk.  <p>  This is idempotent: removing a database that is not registered succeeds and does nothing, so a client  does not have to check first.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**database_id** | **String** | id of the database to remove. | [required] |
**delete** | Option<**bool**> | if true, the database file is deleted from disk and the data is lost. If false (the                    default), only the registration is removed and the file is kept, so the database can                    be registered again later. |  |[default to false]

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_database

> models::SearchableDatabase update_database(database_id, searchable_database_parameters)
Change the settings of an existing custom database

Change the settings of an existing custom database.  <p>  NOT IMPLEMENTED YET: changing the display name and the retention time matching flag of an existing database  is not supported so far, and every request currently fails. The request and response shape is settled  though, so a client can be written against this endpoint today: it will start succeeding in a future  version without any change on the client side.  <p>  Until then, create a new database with the desired settings and import into it.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**database_id** | **String** | id of the database to update. | [required] |
**searchable_database_parameters** | Option<[**SearchableDatabaseParameters**](SearchableDatabaseParameters.md)> | the settings to apply. |  |

### Return type

[**models::SearchableDatabase**](SearchableDatabase.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


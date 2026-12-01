# SearchableDatabase

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**database_id** | **String** | A unique identifier or name of the database.  Should only contain file path and url save characters  For user databases this is usually the file name. | 
**custom_db** | **bool** | Indicates whether the database is a user managed custom database or if it is a  database that is included in SIRIUS which cannot be modified. | 
**searchable** | **bool** | True when this database can be used as a search parameter.  False if the database is just an additional filter that can be applied after search. | 
**db_date** | Option<**String**> | Date on which the data was imported / database was created. | [optional]
**db_version** | Option<**i32**> | Database schema version. | [optional]
**update_needed** | **bool** | If true the database version is outdated and the database needs to be updated or re-imported before it can be used. | 
**number_of_structures** | Option<**i64**> | Number of unique compounds available in this database. | [optional]
**number_of_formulas** | Option<**i64**> | Number of different molecular formulas available in this database. | [optional]
**number_of_reference_spectra** | Option<**i64**> | Number of reference spectra available in this database | [optional]
**error_message** | Option<**String**> | Error message if the database could not be loaded | [optional]
**display_name** | Option<**String**> | display name of the database  Should be short | [optional]
**location** | Option<**String**> | Storage location of user database  Might be NULL for non-user databases or if default location is used. | [optional]
**match_rt_of_reference_spectra** | Option<**bool**> | Indicates whether this database shall be used to use retention time information for library matching.  Typically used for in-house spectral libraries that were measured on the same  chromatographic setup as the samples being analysed, so that retention times are comparable. | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



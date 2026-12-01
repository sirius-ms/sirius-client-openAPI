# SearchableDatabaseParameters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | Option<**String**> | display name of the database  Should be short | [optional]
**location** | Option<**String**> | Storage location of user database  Might be NULL for non-user databases or if default location is used. | [optional]
**match_rt_of_reference_spectra** | Option<**bool**> | Indicates whether this database shall be used to use retention time information for library matching.  Typically used for in-house spectral libraries that were measured on the same  chromatographic setup as the samples being analyzed, so that retention times are comparable. | [optional][default to false]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



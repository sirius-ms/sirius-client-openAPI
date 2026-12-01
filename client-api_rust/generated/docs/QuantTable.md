# QuantTable

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**quantification_measure** | Option<[**models::QuantMeasure**](QuantMeasure.md)> |  | [optional]
**row_type** | Option<[**models::QuantRowType**](QuantRowType.md)> |  | [optional]
**row_ids** | Option<**Vec<String>**> | Ids of the quantified objects, features or compounds depending on the row type. | [optional]
**column_ids** | Option<**Vec<String>**> | Ids of the runs the objects are quantified in. | [optional]
**column_names** | Option<**Vec<String>**> | Names of the runs the objects are quantified in, in the order of columnIds.  <p>  Optional field, only present if requested, since the table can be read by run id alone.  <p>  The name is the one the run carries in the project. It is either the sample name given when the data was  imported, or, if none was given, derived from the measurement itself: the run id inside the file, and only  failing that the file name. A name is therefore not necessarily the name of the file the run came from, and  it is not guaranteed to be unique. Use columnSources to identify the input file, and  columnIds to identify the run. | [optional]
**column_sources** | Option<**Vec<String>**> | Files the runs were imported from, in the order of columnIds, to relate a column back to the input  data. Same value as the source of the corresponding run.  <p>  Optional field, only present if requested, since it is not needed to read the table. | [optional]
**values** | Option<[**Vec<Vec<f64>>**](Vec.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



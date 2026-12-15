# Run

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**run_id** | Option<**String**> | Identifier | [optional]
**name** | Option<**String**> | Informative, human-readable name of the run | [optional]
**source** | Option<**String**> | Source location | [optional]
**chromatography** | Option<**String**> | Chromatography the run was measured with, e.g. 'Liquid Chromatography'. | [optional]
**ionization** | Option<**String**> | Ionization the run was measured with, named as in the HUPO PSI-MS controlled vocabulary,  e.g. 'electrospray ionization'. | [optional]
**fragmentation** | Option<**String**> | Fragmentation the run was measured with, named as in the HUPO PSI-MS controlled vocabulary,  e.g. 'beam-type collision-induced dissociation'. | [optional]
**mass_analyzers** | Option<**Vec<String>**> | Mass analyzers of the instrument the run was measured on, named as in the HUPO PSI-MS  controlled vocabulary, e.g. 'orbitrap'. | [optional]
**tags** | Option<[**std::collections::HashMap<String, models::Tag>**](Tag.md)> | Key: tagName, value: tag | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



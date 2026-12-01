# StructureDbSearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | Option<**bool**> | Indicates whether the tool is enabled. | [optional]
**structure_search_dbs** | Option<**Vec<String>**> | Structure databases to search in, If expansive search is enabled this DB selection will be expanded to PubChem  if no high confidence hit was found in the selected databases.  <p>  Defaults to BIO + Custom Databases. Possible values are available via the Database API. | [optional]
**tag_structures_with_lipid_class** | Option<**bool**> | Candidates matching the lipid class estimated by El Gordo will be tagged.  The lipid class will only be available if El Gordo predicts that the MS/MS is a lipid spectrum.  If this parameter is set to 'false' El Gordo will still be executed and e.g. improve the fragmentation  tree, but the matching structure candidates will not be tagged if they match lipid class. | [optional]
**expansive_search_confidence_mode** | Option<[**models::ConfidenceMode**](ConfidenceMode.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



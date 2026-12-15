# FeatureAnnotations

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**formula_annotation** | Option<[**models::FormulaCandidate**](FormulaCandidate.md)> |  | [optional]
**structure_annotation** | Option<[**models::StructureCandidateScored**](StructureCandidateScored.md)> |  | [optional]
**compound_class_annotation** | Option<[**models::CompoundClasses**](CompoundClasses.md)> |  | [optional]
**confidence_exact_match** | Option<**f64**> | Confidence Score that represents the confidence whether the top hit is correct. | [optional]
**confidence_approx_match** | Option<**f64**> | Confidence Score that represents the confidence whether the top hit or a very similar hit (estimated by MCES distance) is correct. | [optional]
**expansive_search_state** | Option<[**models::ConfidenceMode**](ConfidenceMode.md)> |  | [optional]
**specified_databases** | Option<**Vec<String>**> | List of databases that have been specified for structure db search. Null if no structure db search has been performed. | [optional]
**expanded_databases** | Option<**Vec<String>**> | List of databases that have been used to expand search space during expansive search. Null if no structure db search has been performed. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



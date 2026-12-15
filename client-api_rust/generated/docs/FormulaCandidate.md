# FormulaCandidate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**formula_id** | Option<**String**> | Unique identifier of this formula candidate | [optional]
**molecular_formula** | Option<**String**> | Molecular formula of this formula candidate. | [optional]
**adduct** | Option<**String**> | Adduct of this formula candidate | [optional]
**rank** | Option<**i32**> |  | [optional]
**sirius_score_normalized** | Option<**f64**> | Normalized Sirius Score of the formula candidate.  If NULL result is not available | [optional]
**sirius_score** | Option<**f64**> | Sirius Score (isotope + tree score) of the formula candidate.  If NULL result is not available | [optional]
**isotope_score** | Option<**f64**> |  | [optional]
**tree_score** | Option<**f64**> |  | [optional]
**zodiac_score** | Option<**f64**> | Zodiac Score of the formula candidate.  If NULL result is not available | [optional]
**num_of_explained_peaks** | Option<**i32**> |  | [optional]
**num_of_explainable_peaks** | Option<**i32**> |  | [optional]
**total_explained_intensity** | Option<**f64**> |  | [optional]
**median_mass_deviation** | Option<[**models::Deviation**](Deviation.md)> |  | [optional]
**fragmentation_tree** | Option<[**models::FragmentationTree**](FragmentationTree.md)> |  | [optional]
**annotated_spectrum** | Option<[**models::AnnotatedSpectrum**](AnnotatedSpectrum.md)> |  | [optional]
**isotope_pattern_annotation** | Option<[**models::IsotopePatternAnnotation**](IsotopePatternAnnotation.md)> |  | [optional]
**lipid_annotation** | Option<[**models::LipidAnnotation**](LipidAnnotation.md)> |  | [optional]
**predicted_fingerprint** | Option<**Vec<f64>**> | Probabilistic molecular fingerprint predicted by CSI:FingerID | [optional]
**compound_classes** | Option<[**models::CompoundClasses**](CompoundClasses.md)> |  | [optional]
**canopus_prediction** | Option<[**models::CanopusPrediction**](CanopusPrediction.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



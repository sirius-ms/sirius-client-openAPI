# ConsensusAnnotationsCsi

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**selection_criterion** | Option<[**models::ConsensusCriterionCsi**](ConsensusCriterionCSI.md)> |  | [optional]
**csi_finger_id_structure** | Option<[**models::StructureCandidate**](StructureCandidate.md)> |  | [optional]
**confidence_exact_match** | Option<**f64**> | Confidence value that represents the certainty that reported consensus structure is exactly the measured one  If multiple features support this consensus structure the maximum confidence is reported | [optional]
**confidence_approx_match** | Option<**f64**> | Confidence value that represents the certainty that the exact consensus structure or a very similar  structure (e.g. measured by Maximum Common Edge Subgraph Distance) is the measured one.  If multiple features support this consensus structure the maximum confidence is reported | [optional]
**molecular_formula** | Option<**String**> | Molecular formula of the consensus annotation  Might be null if no consensus formula is available. | [optional]
**compound_classes** | Option<[**models::CompoundClasses**](CompoundClasses.md)> |  | [optional]
**supporting_feature_ids** | Option<**Vec<String>**> | FeatureIds where the topAnnotation supports this annotation. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



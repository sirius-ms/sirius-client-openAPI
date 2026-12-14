# Compound

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**compound_id** | Option<**String**> | Unique id of the compound entity. | [optional]
**name** | Option<**String**> | Some (optional) human-readable name | [optional]
**rt_start_seconds** | Option<**f64**> | The merged/consensus retention time start (earliest rt) of the compound | [optional]
**rt_end_seconds** | Option<**f64**> | The merged/consensus retention time end (latest rt) of the compound | [optional]
**neutral_mass** | Option<**f64**> | Neutral mass of the compound. Ion mass minus the mass of the assigned adduct of each feature of  the compound should result in the same neutral mass | [optional]
**features** | Option<[**Vec<models::AlignedFeature>**](AlignedFeature.md)> | List of aligned features (adducts) that belong to the compound | [optional]
**consensus_annotations** | Option<[**models::ConsensusAnnotationsCsi**](ConsensusAnnotationsCSI.md)> |  | [optional]
**consensus_annotations_de_novo** | Option<[**models::ConsensusAnnotationsDeNovo**](ConsensusAnnotationsDeNovo.md)> |  | [optional]
**custom_annotations** | Option<[**models::ConsensusAnnotationsCsi**](ConsensusAnnotationsCSI.md)> |  | [optional]
**tags** | Option<[**std::collections::HashMap<String, models::Tag>**](Tag.md)> | Key: tagName, value: tag | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



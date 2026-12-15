# BioTransformerParameters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cyp450_mode** | Option<[**models::Cyp450Mode**](Cyp450Mode.md)> |  | 
**p2_mode** | Option<[**models::P2Mode**](P2Mode.md)> |  | 
**use_db** | Option<**bool**> | Specify whether structures should additionally be retrieved from the HMDB database. | [optional][default to true]
**bio_transformer_sequence_steps** | [**Vec<models::BioTransformerSequenceStep>**](BioTransformerSequenceStep.md) | Specify BioTransformerSequenceSteps to be applied to input structures. MultiStep MetabolicTransformations can  only be used as singletons (list size of one). | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



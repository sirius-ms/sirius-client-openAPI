# BioTransformerParameters

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cyp450_mode** | Option<[**models::Cyp450Mode**](Cyp450Mode.md)> |  | 
**p2_mode** | Option<[**models::P2Mode**](P2Mode.md)> |  | 
**use_db** | Option<**bool**> | Additionally look up known biotransformations in the online HMDB database (a third-party MySQL server  operated by the BioTransformer authors), instead of relying on rule-based prediction alone.  <p>  WARNING: when enabled, the first block of the InChIKey (the 2D skeleton) of every input structure and  of every predicted intermediate metabolite is sent to that external server over the internet. Do not  enable this for confidential structures. Requires internet access; the lookup fails without it.  Disabled by default. | [optional][default to false]
**bio_transformer_sequence_steps** | [**Vec<models::BioTransformerSequenceStep>**](BioTransformerSequenceStep.md) | Specify BioTransformerSequenceSteps to be applied to input structures. MultiStep MetabolicTransformations can  only be used as singletons (list size of one). | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



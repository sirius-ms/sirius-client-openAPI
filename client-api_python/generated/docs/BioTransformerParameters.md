# BioTransformerParameters


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**cyp450_mode** | [**Cyp450Mode**](Cyp450Mode.md) |  | [default to Cyp450Mode.COMBINED]
**p2_mode** | [**P2Mode**](P2Mode.md) |  | [default to P2Mode.BT_RULE_BASED]
**use_db** | **bool** | Additionally look up known biotransformations in the online HMDB database (a third-party MySQL server  operated by the BioTransformer authors), instead of relying on rule-based prediction alone.  &lt;p&gt;  WARNING: when enabled, the first block of the InChIKey (the 2D skeleton) of every input structure and  of every predicted intermediate metabolite is sent to that external server over the internet. Do not  enable this for confidential structures. Requires internet access; the lookup fails without it.  Disabled by default. | [optional] [default to False]
**bio_transformer_sequence_steps** | [**List[BioTransformerSequenceStep]**](BioTransformerSequenceStep.md) | Specify BioTransformerSequenceSteps to be applied to input structures. MultiStep MetabolicTransformations can  only be used as singletons (list size of one). | 

## Example

```python
from PySirius.models.bio_transformer_parameters import BioTransformerParameters

# TODO update the JSON string below
json = "{}"
# create an instance of BioTransformerParameters from a JSON string
bio_transformer_parameters_instance = BioTransformerParameters.from_json(json)
# print the JSON string representation of the object
print(BioTransformerParameters.to_json())

# convert the object into a dict
bio_transformer_parameters_dict = bio_transformer_parameters_instance.to_dict()
# create an instance of BioTransformerParameters from a dict
bio_transformer_parameters_from_dict = BioTransformerParameters.from_dict(bio_transformer_parameters_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



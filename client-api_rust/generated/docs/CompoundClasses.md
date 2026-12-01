# CompoundClasses

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**npc_pathway** | Option<[**models::CompoundClass**](CompoundClass.md)> |  | [optional]
**npc_superclass** | Option<[**models::CompoundClass**](CompoundClass.md)> |  | [optional]
**npc_class** | Option<[**models::CompoundClass**](CompoundClass.md)> |  | [optional]
**classy_fire_lineage** | Option<[**Vec<models::CompoundClass>**](CompoundClass.md)> | Most likely ClassyFire lineage, ordered from least specific to most specific class  classyFireLineage.get(classyFireLineage.size() - 1) gives the most specific ClassyFire compound class annotation | [optional]
**classy_fire_alternatives** | Option<[**Vec<models::CompoundClass>**](CompoundClass.md)> | Alternative ClassyFire classes with high probability that do not fit into the lineage | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



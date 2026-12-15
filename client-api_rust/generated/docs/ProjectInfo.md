# ProjectInfo

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**project_id** | Option<**String**> | A user-selected unique name of the project for easy access. | [optional]
**location** | Option<**String**> | Storage location of the project. | [optional]
**description** | Option<**String**> | Description of this project. | [optional]
**r#type** | Option<[**models::ProjectType**](ProjectType.md)> |  | [optional]
**compatible** | Option<**bool**> | Indicates whether computed results (e.g. fingerprints, compound classes) are compatible with the backend.  If true, the project is up-to-date and there are no restrictions regarding usage.  If false, the project is incompatible and therefore \"read only\" until the incompatible results have been removed. See the updateProject endpoint for further information.  If NULL, the information has not been requested. | [optional]
**num_of_features** | Option<**i32**> | Number of features (aligned over runs) in this project. If NULL, information has not been requested (See OptField 'sizeInformation'). | [optional]
**num_of_compounds** | Option<**i32**> | Number of compounds (group of ion identities) in this project. If NULL, information has not been requested (See OptField 'sizeInformation') or might be unavailable for this project type. | [optional]
**num_of_bytes** | Option<**i64**> | Size in bytes this project consumes on disk. If NULL, information has not been requested (See OptField 'sizeInformation'). | [optional]
**compaction_recommended** | Option<**bool**> | Whether compacting this project would reclaim markedly more space than an ordinary compaction does, so  that it is worth offering. What makes it worthwhile varies - a project written in an older, space-wasting  storage format, or a large amount of data removed from it.  If NULL, the information has not been requested (See OptField 'sizeInformation'). | [optional]
**detected_adducts** | Option<**HashSet<String>**> | Set of all detected adducts available in this project. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



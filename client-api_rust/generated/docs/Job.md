# Job

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Unique identifier to access the job via the API | [optional]
**command** | Option<**String**> | Command string of the executed Task | [optional]
**progress** | Option<[**models::JobProgress**](JobProgress.md)> |  | [optional]
**affected_compound_ids** | Option<**Vec<String>**> | List of compoundIds that are affected by this job.  This list will also contain compoundIds where not all features of the compound are affected by the job.  If this job is creating compounds (e.g. data import jobs) this value will be NULL until the job has finished | [optional]
**affected_aligned_feature_ids** | Option<**Vec<String>**> | List of alignedFeatureIds that are affected by this job.  If this job is creating features (e.g. data import jobs) this value will be NULL until the job has finished | [optional]
**job_effect** | Option<[**models::JobEffect**](JobEffect.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



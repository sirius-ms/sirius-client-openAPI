# JobProgress

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**indeterminate** | Option<**bool**> | Is the progress indeterminate or not | [optional]
**state** | Option<[**models::JobState**](JobState.md)> |  | [optional]
**current_progress** | Option<**i64**> | Current progress value of the job. | [optional]
**max_progress** | Option<**i64**> | Progress value to reach (might also change during execution) | [optional]
**message** | Option<**String**> | Progress information and warnings. | [optional]
**error_message** | Option<**String**> | Error message if the job did not finish successfully. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



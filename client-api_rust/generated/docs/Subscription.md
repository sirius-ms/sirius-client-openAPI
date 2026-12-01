# Subscription

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**sid** | Option<**String**> | Unique identifier of this subscription | [optional]
**subscriber_id** | Option<**String**> | ID of the owner of the subscription.  This can be the ID of any SubscriptionOwner (e.g. TagGroup or User)  depending on the level at which a subscription is valid. | [optional]
**subscriber_name** | Option<**String**> | Optional name of the owner of this subscription | [optional]
**expiration_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**start_date** | Option<**chrono::DateTime<chrono::FixedOffset>**> |  | [optional]
**count_queries** | Option<**bool**> |  | [optional]
**instance_limit** | Option<**i32**> | Limit of instances (features) that can be computed with this subscription | [optional]
**instance_hash_recording_time** | Option<**i32**> | Hash is used to allow recomputing identical data without increasing counted instances (features).  The recording time is the amount of time an instance is memorized. | [optional]
**max_queries_per_instance** | Option<**i32**> | Maximum number of queries (e.g. prediction) that can be performed  for one instance before it is counted another time. | [optional]
**max_user_accounts** | Option<**i32**> |  | [optional]
**service_url** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**tos** | Option<**String**> |  | [optional]
**pp** | Option<**String**> |  | [optional]
**allowed_features** | Option<[**models::AllowedFeatures**](AllowedFeatures.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



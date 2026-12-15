# Feature

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**feature_id** | Option<**String**> | Identifier | [optional]
**aligned_feature_id** | Option<**String**> | ID of the AlignedFeature this feature belongs to | [optional]
**run_id** | Option<**String**> | ID of the run this feature belongs to | [optional]
**average_mz** | Option<**f64**> | Average m/z over the whole feature | [optional]
**apex_mz** | Option<**f64**> | m/z at the apex of the feature, the m/z this feature was measured at in its run | [optional]
**rt_start_seconds** | Option<**f64**> | Start of the feature on the retention time axis in seconds | [optional]
**rt_end_seconds** | Option<**f64**> | End of the feature on the retention time axis in seconds | [optional]
**rt_apex_seconds** | Option<**f64**> | Apex of the feature on the retention time axis in seconds | [optional]
**rt_fwhm_seconds** | Option<**f64**> | Full width at half maximum of the feature on the retention time axis in seconds | [optional]
**apex_intensity** | Option<**f64**> | Feature quantity measured as the intensity of the apex of the feature | [optional]
**area_under_curve** | Option<**f64**> | Feature quantity measured as the area under the curve of the whole feature | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



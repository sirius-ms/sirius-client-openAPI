# AlignedFeature

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**aligned_feature_id** | Option<**String**> | Unique identifier of the aligned feature within the project. | [optional]
**compound_id** | Option<**String**> | Identifier of the compound the feature belongs to.  Features that are different adducts or isotopologues of the same molecule share it. | [optional]
**name** | Option<**String**> | Informative, human-readable name of the feature. | [optional]
**external_feature_id** | Option<**String**> | Externally provided FeatureId (e.g. by some preprocessing tool).  This FeatureId is NOT used by SIRIUS but is stored to ease mapping information back to the source. | [optional]
**ion_mass** | Option<**f64**> | Mass-to-charge ratio (m/z) of the precursor ion of the feature. | [optional]
**intensity** | Option<[**models::Intensity**](Intensity.md)> |  | [optional]
**charge** | **i32** | Ion mode (charge) the feature has been measured in. | 
**detected_adducts** | **HashSet<String>** | Adducts that have been detected for the feature during preprocessing.  Never empty: if no adduct could be detected, the unknown ion type matching the feature's  charge ([M+?]+ or [M+?]-) is reported instead, so every feature is filterable by adduct. | 
**rt_start_seconds** | Option<**f64**> | Start of the retention time range the feature was detected in, in seconds. | [optional]
**rt_end_seconds** | Option<**f64**> | End of the retention time range the feature was detected in, in seconds. | [optional]
**rt_apex_seconds** | Option<**f64**> | Retention time of the intensity apex of the feature, in seconds. | [optional]
**quality** | Option<[**models::DataQuality**](DataQuality.md)> |  | [optional]
**has_ms1** | Option<**bool**> | If true, the feature has at least one MS1 spectrum | [optional]
**has_ms_ms** | Option<**bool**> | If true, the feature has at least one MS/MS spectrum | [optional]
**ms_data** | Option<[**models::MsData**](MsData.md)> |  | [optional]
**top_annotations** | Option<[**models::FeatureAnnotations**](FeatureAnnotations.md)> |  | [optional]
**top_annotations_de_novo** | Option<[**models::FeatureAnnotations**](FeatureAnnotations.md)> |  | [optional]
**computing** | Option<**bool**> | Write lock for the feature. If the feature is locked no write operations are possible.  True if any computation is modifying the feature or its results. | [optional]
**computed_tools** | Option<[**models::ComputedSubtools**](ComputedSubtools.md)> |  | [optional]
**qualities** | Option<[**std::collections::HashMap<String, models::DataQuality>**](DataQuality.md)> | Qualities per top level quality category. | [optional]
**tags** | Option<[**std::collections::HashMap<String, models::Tag>**](Tag.md)> | Key: tagName, value: tag | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



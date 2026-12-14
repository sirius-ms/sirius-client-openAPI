# FeatureImport

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**external_feature_id** | Option<**String**> | Externally provided FeatureId (by some preprocessing tool). This FeatureId is NOT used by SIRIUS but is stored to ease mapping information back to the source. | [optional]
**ion_mass** | **f64** |  | 
**charge** | **i32** |  | 
**detected_adducts** | Option<**HashSet<String>**> | Detected adducts of this feature. Can be NULL or empty if no adducts are known. | [optional]
**rt_start_seconds** | Option<**f64**> |  | [optional]
**rt_end_seconds** | Option<**f64**> |  | [optional]
**rt_apex_seconds** | Option<**f64**> |  | [optional]
**data_quality** | Option<[**models::DataQuality**](DataQuality.md)> |  | [optional]
**merged_ms1** | Option<[**models::BasicSpectrum**](BasicSpectrum.md)> |  | [optional]
**ms1_spectra** | Option<[**Vec<models::BasicSpectrum>**](BasicSpectrum.md)> | List of MS1Spectra belonging to this feature. These spectra will be merged and only a representative  mergedMs1 spectrum will be stored in SIRIUS. At least one of these spectra should contain the  isotope pattern of the precursor ion.  Note: Will be ignored if 'mergedMs1' is given. | [optional]
**ms2_spectra** | Option<[**Vec<models::BasicSpectrum>**](BasicSpectrum.md)> | List of MS/MS spectra that belong to this feature. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# SpectralLibraryMatch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**spec_match_id** | Option<**String**> |  | [optional]
**rank** | Option<**i32**> |  | [optional]
**similarity** | **f32** | Similarity between query and reference spectrum | 
**shared_peaks** | Option<**i32**> | Number of shared/matched peaks | [optional]
**shared_peak_mapping** | Option<[**Vec<models::PeakPair>**](PeakPair.md)> | List of paired/matched peak indices.   Maps indices of peaks from the query spectrum (mass sorted)  to indices of matched peaks in the reference spectrum (mass sorted) | [optional]
**query_spectrum_index** | **i32** |  | 
**db_name** | Option<**String**> |  | [optional]
**db_id** | Option<**String**> |  | [optional]
**uuid** | **i64** |  | 
**splash** | Option<**String**> |  | [optional]
**molecular_formula** | Option<**String**> |  | [optional]
**adduct** | Option<**String**> |  | [optional]
**exact_mass** | Option<**f64**> |  | [optional]
**smiles** | Option<**String**> |  | [optional]
**r#type** | Option<[**models::SpectralMatchType**](SpectralMatchType.md)> |  | [optional]
**inchi_key** | **String** |  | 
**reference_spectrum_type** | Option<[**models::SpectrumType**](SpectrumType.md)> |  | [optional]
**reference_spectrum** | Option<[**models::BasicSpectrum**](BasicSpectrum.md)> |  | [optional]
**query_spectrum_type** | Option<[**models::SpectrumType**](SpectrumType.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



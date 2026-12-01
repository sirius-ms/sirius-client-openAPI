# SpectralLibrarySearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**enabled** | Option<**bool**> | Indicates whether the tool is enabled. | [optional]
**spectra_search_dbs** | Option<**Vec<String>**> | Structure Databases with Reference spectra to search in.  <p>  Defaults to BIO + Custom Databases. Possible values are available via the Database API. | [optional]
**precursor_deviation_ppm** | Option<**f64**> | Maximum allowed mass deviation in ppm for matching the precursor. If not specified, the same value as for the peaks is used. | [optional]
**min_similarity** | Option<**f32**> | Minimal spectral similarity of a spectral match to be considered a hit. | [optional]
**min_num_of_peaks** | Option<**i32**> | Minimal number of matching peaks of a spectral match to be considered a hit. | [optional]
**enable_analogue_search** | Option<**bool**> | Enable analogue search in addition to the identity spectral library search | [optional]
**min_similarity_analogue** | Option<**f32**> | Minimal spectral similarity of a spectral match to be considered an analogue hit. | [optional]
**min_num_of_peaks_analogue** | Option<**i32**> | Minimal number of matching peaks of a spectral match to be considered an analogue hit. | [optional]
**scoring** | Option<[**models::SpectralMatchingType**](SpectralMatchingType.md)> |  | [optional]
**peak_deviation_ppm** | Option<**f64**> | NO LONGER SUPPORTED (IGNORED)  Maximum allowed mass deviation in ppm for matching peaks. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



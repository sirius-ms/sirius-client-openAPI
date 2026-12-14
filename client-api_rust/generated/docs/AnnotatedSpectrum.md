# AnnotatedSpectrum

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> | Optional display name of this spectrum. | [optional]
**ms_level** | Option<**i32**> | MS level of the measured spectrum.  Artificial spectra with no msLevel (e.g. Simulated Isotope patterns) use null or zero | [optional]
**collision_energy** | Option<**String**> | Collision energy used for MS/MS spectra  Null for spectra where collision energy is not applicable | [optional]
**instrument** | Option<**String**> | Instrument information. | [optional]
**precursor_mz** | Option<**f64**> | Precursor m/z of the MS/MS spectrum  Null for spectra where precursor m/z is not applicable | [optional]
**scan_number** | Option<**i32**> | Scan number of the spectrum.  Might be null for artificial spectra with no scan number (e.g. Simulated Isotope patterns or merged spectra) | [optional]
**cosine_query** | **bool** | True if spectrum is in cosine query normalized format.  Such spectrum is compatible with SpectralLibraryMatch peak assignments to reference spectra. | [default to false]
**precursor_peak** | Option<[**models::SimplePeak**](SimplePeak.md)> |  | [optional]
**peaks** | [**Vec<models::AnnotatedPeak>**](AnnotatedPeak.md) | The peaks of this spectrum which might contain additional annotations such as molecular formulas. | 
**abs_intensity_factor** | Option<**f64**> | Factor to convert relative intensities to absolute intensities.  Might be null or 1 for spectra where absolute intensities are not available (e.g. artificial or merged spectra)  <p>  DEPRECATED: Spectra are always returned with raw intensities.  Use provided normalization factors to normalize on the fly. | [optional]
**max_norm_factor** | Option<**f64**> | Factor to convert absolute intensities to MAX norm. | [optional]
**sum_norm_factor** | Option<**f64**> | Factor to convert absolute intensities to SUM norm. | [optional]
**l2_norm_factor** | Option<**f64**> | Factor to convert absolute intensities to L2 (Euclidean) norm. | [optional]
**first_peak_norm_factor** | Option<**f64**> | Factor to convert absolute intensities to normalize intensities by first peak intensity. | [optional]
**spectrum_annotation** | Option<[**models::SpectrumAnnotation**](SpectrumAnnotation.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



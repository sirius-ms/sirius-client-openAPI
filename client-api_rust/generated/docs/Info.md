# Info

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**night_sky_api_version** | Option<**String**> | API version of the SIRIUS Nightsky API | [optional]
**sirius_version** | Option<**String**> | Version of the SIRIUS application | [optional]
**latest_sirius_version** | Option<**String**> | Latest available Version of the SIRIUS application | [optional]
**latest_sirius_link** | Option<**String**> | Link to the latest available Version of the SIRIUS application | [optional]
**update_available** | Option<**bool**> | True if a newer SIRIUS version is available. | [optional]
**sirius_lib_version** | Option<**String**> | Version of the SIRIUS libraries | [optional]
**finger_id_lib_version** | Option<**String**> | Version of the CSI:FingerID libraries | [optional]
**chem_db_version** | Option<**String**> | Version of the Chemical Database available via SIRIUS web services | [optional]
**finger_id_model_version** | Option<**String**> | Version of the Machine learning models used for Fingerprint, Compound Class and Structure Prediction  Not available if web service is not reachable. | [optional]
**fingerprint_id** | Option<**String**> | Version of the Molecular Fingerprint used by SIRIUS | [optional]
**available_ilp_solvers** | [**Vec<models::Solver>**](Solver.md) | Set of solvers that are configured correctly and can be loaded | 
**supported_ilp_solvers** | **std::collections::HashMap<String, String>** | Set of ILP solvers that are supported, and their version information | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



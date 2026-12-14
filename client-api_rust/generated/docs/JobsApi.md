# \JobsApi

All URIs are relative to *http://localhost:8080*

Method | HTTP request | Description
------------- | ------------- | -------------
[**delete_job**](JobsApi.md#delete_job) | **DELETE** /api/projects/{projectId}/jobs/{jobId} | Delete job.
[**delete_job_config**](JobsApi.md#delete_job_config) | **DELETE** /api/job-configs/{name} | Delete job configuration with given name.
[**delete_jobs**](JobsApi.md#delete_jobs) | **DELETE** /api/projects/{projectId}/jobs | Delete ALL jobs.
[**get_command**](JobsApi.md#get_command) | **POST** /api/job-configs/get-command | Get a CLI command for the given job configuration.
[**get_default_job_config**](JobsApi.md#get_default_job_config) | **GET** /api/default-job-config | Request default job configuration
[**get_job**](JobsApi.md#get_job) | **GET** /api/projects/{projectId}/jobs/{jobId} | Get job information and its current state and progress (if available).
[**get_job_config**](JobsApi.md#get_job_config) | **GET** /api/job-configs/{name} | Request job configuration with given name.
[**get_job_config_names**](JobsApi.md#get_job_config_names) | **GET** /api/job-config-names | [DEPRECATED] Get all (non-default) job configuration names  
[**get_job_configs**](JobsApi.md#get_job_configs) | **GET** /api/job-configs | Request all available job configurations
[**get_jobs**](JobsApi.md#get_jobs) | **GET** /api/projects/{projectId}/jobs | [DEPRECATED] Get list of all available jobs with information such as current state and progress (if available)
[**get_jobs_page**](JobsApi.md#get_jobs_page) | **GET** /api/projects/{projectId}/jobs/page | Get Page of jobs with information such as current state and progress (if available).
[**has_jobs**](JobsApi.md#has_jobs) | **GET** /api/projects/{projectId}/has-jobs | 
[**save_job_config**](JobsApi.md#save_job_config) | **POST** /api/job-configs/{name} | Add new job configuration with given name.
[**start_job**](JobsApi.md#start_job) | **POST** /api/projects/{projectId}/jobs | Start computation for given compounds and with given parameters.
[**start_job_from_config**](JobsApi.md#start_job_from_config) | **POST** /api/projects/{projectId}/jobs/from-config | Start computation for given compounds and with parameters from a stored job-config.



## delete_job

> delete_job(project_id, job_id, cancel_if_running, await_deletion)
Delete job.

Delete job. Specify how to behave for running jobs.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to delete job from | [required] |
**job_id** | **String** | of the job to be deleted | [required] |
**cancel_if_running** | Option<**bool**> | If true, job will be canceled if it is not finished. Otherwise,                         deletion will fail for running jobs or request will block until job has finished. |  |[default to true]
**await_deletion** | Option<**bool**> | If true, request will block until deletion succeeded or failed.                         If the job is still running the request will wait until the job has finished. |  |[default to true]

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_job_config

> delete_job_config(name)
Delete job configuration with given name.

Delete job configuration with given name.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | name of the job-config to delete | [required] |

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## delete_jobs

> delete_jobs(project_id, cancel_if_running, await_deletion)
Delete ALL jobs.

Delete ALL jobs. Specify how to behave for running jobs.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to delete jobs from | [required] |
**cancel_if_running** | Option<**bool**> | If true, job will be canceled if it is not finished. Otherwise,                         deletion will fail for running jobs or request will block until job has finished. |  |[default to true]
**await_deletion** | Option<**bool**> | If true, request will block until deletion succeeded or failed.                         If the job is still running the request will wait until the job has finished. |  |[default to true]

### Return type

 (empty response body)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: Not defined

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_command

> Vec<String> get_command(job_submission)
Get a CLI command for the given job configuration.

Get a CLI command for the given job configuration.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**job_submission** | [**JobSubmission**](JobSubmission.md) |  | [required] |

### Return type

**Vec<String>**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_default_job_config

> models::JobSubmission get_default_job_config(include_config_map, move_parameters_to_config_map, include_custom_dbs_for_structure_search)
Request default job configuration

Request default job configuration

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**include_config_map** | Option<**bool**> | if true, generic configmap with-defaults will be included |  |[default to false]
**move_parameters_to_config_map** | Option<**bool**> | if true, object-based parameters will be converted to and added to the generic configMap parameters |  |[default to false]
**include_custom_dbs_for_structure_search** | Option<**bool**> | if true, default database selection of structure db search                                            and spectral library search also contains all available custom databases.                                            If no custom databases are selected, spectral library search is disabled by default. |  |[default to false]

### Return type

[**models::JobSubmission**](JobSubmission.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_job

> models::Job get_job(project_id, job_id, opt_fields)
Get job information and its current state and progress (if available).

Get job information and its current state and progress (if available).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to run jobs on | [required] |
**job_id** | **String** | id of the job to be returned | [required] |
**opt_fields** | Option<[**Vec<models::JobOptField>**](Models__JobOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["progress"]]

### Return type

[**models::Job**](Job.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_job_config

> models::StoredJobSubmission get_job_config(name, move_parameters_to_config_map)
Request job configuration with given name.

Request job configuration with given name.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | name of the job-config to return | [required] |
**move_parameters_to_config_map** | Option<**bool**> | if true, object-based parameters will be converted to and added to the generic configMap parameters |  |[default to false]

### Return type

[**models::StoredJobSubmission**](StoredJobSubmission.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_job_config_names

> Vec<String> get_job_config_names()
[DEPRECATED] Get all (non-default) job configuration names  

[DEPRECATED] Get all (non-default) job configuration names  <p>  [DEPRECATED] Use /job-configs to get all configs with names. This endpoint is based on local file paths and will likely be removed in future versions of this API.

### Parameters

This endpoint does not need any parameter.

### Return type

**Vec<String>**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_job_configs

> Vec<models::StoredJobSubmission> get_job_configs()
Request all available job configurations

Request all available job configurations

### Parameters

This endpoint does not need any parameter.

### Return type

[**Vec<models::StoredJobSubmission>**](StoredJobSubmission.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_jobs

> Vec<models::Job> get_jobs(project_id, opt_fields)
[DEPRECATED] Get list of all available jobs with information such as current state and progress (if available)

[DEPRECATED] Get list of all available jobs with information such as current state and progress (if available).  <p>  [DEPRECATED] Use /jobs/page instead. Loading all jobs at once does not scale for long running projects.  This endpoint will be removed in the next major version of this API.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to run jobs on | [required] |
**opt_fields** | Option<[**Vec<models::JobOptField>**](Models__JobOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["none"]]

### Return type

[**Vec<models::Job>**](Job.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_jobs_page

> models::PagedModelJob get_jobs_page(project_id, page, size, sort, opt_fields)
Get Page of jobs with information such as current state and progress (if available).

Get Page of jobs with information such as current state and progress (if available).

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to run jobs on | [required] |
**page** | Option<**i32**> | Zero-based page index (0..N) |  |[default to 0]
**size** | Option<**i32**> | The size of the page to be returned |  |[default to 20]
**sort** | Option<[**Vec<String>**](String.md)> | Sorting criteria in the format: property,(asc|desc). Default sort order is ascending. Multiple sort criteria are supported. |  |
**opt_fields** | Option<[**Vec<models::JobOptField>**](Models__JobOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["none"]]

### Return type

[**models::PagedModelJob**](PagedModelJob.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## has_jobs

> bool has_jobs(project_id, include_finished)


### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** |  | [required] |
**include_finished** | Option<**bool**> |  |  |[default to false]

### Return type

**bool**

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## save_job_config

> models::StoredJobSubmission save_job_config(name, job_submission, override_existing, move_parameters_to_config_map)
Add new job configuration with given name.

Add new job configuration with given name.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**name** | **String** | name of the job-config to add | [required] |
**job_submission** | [**JobSubmission**](JobSubmission.md) | to add | [required] |
**override_existing** | Option<**bool**> |  |  |[default to false]
**move_parameters_to_config_map** | Option<**bool**> | if true, object-based parameters will be converted to and added to the generic configMap parameters in the return object |  |[default to false]

### Return type

[**models::StoredJobSubmission**](StoredJobSubmission.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## start_job

> models::Job start_job(project_id, job_submission, opt_fields)
Start computation for given compounds and with given parameters.

Start computation for given compounds and with given parameters.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to run jobs on | [required] |
**job_submission** | [**JobSubmission**](JobSubmission.md) | configuration of the job to be submitted | [required] |
**opt_fields** | Option<[**Vec<models::JobOptField>**](Models__JobOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["command","progress"]]

### Return type

[**models::Job**](Job.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## start_job_from_config

> models::Job start_job_from_config(project_id, job_config_name, request_body, recompute, opt_fields)
Start computation for given compounds and with parameters from a stored job-config.

Start computation for given compounds and with parameters from a stored job-config.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**project_id** | **String** | project-space to run jobs on | [required] |
**job_config_name** | **String** | name of the config to be used | [required] |
**request_body** | [**Vec<String>**](String.md) | List of alignedFeatureIds to be computed | [required] |
**recompute** | Option<**bool**> | enable or disable recompute. If null the stored value will be used. |  |
**opt_fields** | Option<[**Vec<models::JobOptField>**](Models__JobOptField.md)> | set of optional fields to be included. Use 'none' only to override defaults. |  |[default to ["command","progress"]]

### Return type

[**models::Job**](Job.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


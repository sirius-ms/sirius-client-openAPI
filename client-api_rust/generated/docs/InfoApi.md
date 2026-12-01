# \InfoApi

All URIs are relative to *http://localhost:8080*

Method | HTTP request | Description
------------- | ------------- | -------------
[**get_connection_check**](InfoApi.md#get_connection_check) | **GET** /api/connection-status | 
[**get_info**](InfoApi.md#get_info) | **GET** /api/info | 



## get_connection_check

> models::ConnectionCheck get_connection_check()


### Parameters

This endpoint does not need any parameter.

### Return type

[**models::ConnectionCheck**](ConnectionCheck.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_info

> models::Info get_info(server_info, update_info)


### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**server_info** | Option<**bool**> |  |  |[default to true]
**update_info** | Option<**bool**> |  |  |[default to true]

### Return type

[**models::Info**](Info.md)

### Authorization

No authorization required

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json, application/problem+json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


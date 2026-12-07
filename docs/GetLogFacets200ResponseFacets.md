# GetLogFacets200ResponseFacets

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | **std::collections::HashMap<String, i32>** | Logs per status | 
**r#type** | **std::collections::HashMap<String, i32>** | Logs per log category | 
**platform** | **std::collections::HashMap<String, i32>** | Logs per platform | 
**route** | **std::collections::HashMap<String, i32>** | Most frequent API routes (route pattern to count) | 
**route_total** | **i32** | Distinct routes in the window | 
**account** | **std::collections::HashMap<String, i32>** | Most frequent connected accounts (account ID to count) | 
**account_total** | **i32** | Distinct accounts in the window | 
**error** | **std::collections::HashMap<String, i32>** | Most frequent error messages among failed logs | 
**error_total** | **i32** | Distinct error messages in the window | 
**status_code** | **std::collections::HashMap<String, i32>** | Logs per HTTP status code | 
**api_key** | **std::collections::HashMap<String, i32>** | Most frequent API keys by request count (API key ID to count) | 
**api_key_total** | **i32** | Distinct API keys in the window | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



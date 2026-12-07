# BusinessAgentConnector

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**name** | **String** |  | 
**description** | Option<**String**> |  | [optional]
**base_url** | **String** |  | 
**connector_protocol** | Option<**String**> |  | [optional]
**auth_type** | **AuthType** |  (enum: OAUTH2_CLIENT_CREDENTIALS, API_KEY, NONE) | 
**auth_config** | Option<**std::collections::HashMap<String, serde_json::Value>**> | What Meta stores for the connector's auth (for example oauth2_client_credentials with token_url and client_id), without secret values. | [optional]
**user_auth_injection_config** | Option<[**models::BusinessAgentConnectorUserAuthInjectionConfig**](BusinessAgentConnectorUserAuthInjectionConfig.md)> |  | [optional]
**requires_certificate** | Option<**bool**> |  | [optional]
**mcp_tool_sync** | Option<**std::collections::HashMap<String, serde_json::Value>**> |  | [optional]
**mtls_config** | Option<**std::collections::HashMap<String, serde_json::Value>**> | Certificate details, without client_key or private_key. | [optional]
**connection_status** | Option<[**models::BusinessAgentConnectorConnectionStatus**](BusinessAgentConnectorConnectionStatus.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



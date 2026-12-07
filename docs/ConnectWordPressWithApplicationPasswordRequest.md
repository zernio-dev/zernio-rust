# ConnectWordPressWithApplicationPasswordRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**profile_id** | **String** | Your Zernio profile ID (get from /v1/profiles). | 
**site_url** | **String** | HTTPS base URL of the WordPress installation, including a subdirectory path when applicable. | 
**username** | **String** | WordPress login name. A colon is not allowed. | 
**application_password** | **String** | Application password created for the WordPress user. Spaces in WordPress display formatting are accepted. | 
**reconnect_account_id** | Option<**String**> | The WordPress site connection being reconnected. In a workspace with no billing set up, the connect is allowed only when it returns to that same site. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



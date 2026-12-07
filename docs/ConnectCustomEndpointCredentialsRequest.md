# ConnectCustomEndpointCredentialsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**url** | **String** | The https URL the conversions are POSTed to, on port 443 (or 8443). No user or password in it. | 
**headers** | Option<**std::collections::HashMap<String, String>**> | Headers sent with every request, such as `Authorization: Bearer <token>` or `X-Api-Key`. Stored encrypted. `Content-Type`, `User-Agent`, `Host` and the `webhook-*` headers are set by Zernio and cannot be replaced. | [optional]
**signing_secret** | Option<**String**> | The secret requests are signed with: `whsec_` and 24 to 64 base64-encoded bytes, the Standard Webhooks format. Leave it out to keep the endpoint's current one, or to have Zernio make one. | [optional]
**name** | Option<**String**> | Optional display name. Defaults to the URL's host. | [optional]
**profile_id** | **String** | Your Zernio profile ID | 
**state** | Option<**String**> | Optional state passthrough for the connect flow. | [optional]
**redirect_url** | Option<**String**> | Optional URL to redirect to after a successful connection, echoed back as redirectUrl. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



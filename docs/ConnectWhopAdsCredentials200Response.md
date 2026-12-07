# ConnectWhopAdsCredentials200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**account_id** | Option<**String**> | The Zernio account id (platform `whopads`) to use as `{accountId}` on the tracking-tags routes. | [optional]
**whop_account_id** | Option<**String**> | The Whop account id (`biz_...`), which is also the tracking tag id. | [optional]
**account_name** | Option<**String**> |  | [optional]
**sales_webhook_registered** | Option<**bool**> | Whether Zernio registered its sales webhook on the account. False when the key lacks the developer:manage_webhook permission: the pixel works and sales are not counted. | [optional]
**redirect_url** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# ConnectAppLovinAdsCredentialsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**api_key** | Option<**String**> | Conversion API key from the Keys page of AppLovin Axon Ads Manager. Sent with eventKey. | [optional]
**event_key** | Option<**String**> | Event Key from the Keys page of AppLovin Axon Ads Manager: 8 to 128 letters, digits, dots, dashes or underscores. Sent with apiKey. | [optional]
**campaign_api_key** | Option<**String**> | Campaign Management API key from the Keys page of ads.axon.ai (visible to account Admins only). Sent with accountId. Lets Zernio read, create and manage campaigns and creative sets. | [optional]
**account_id** | Option<**String**> | Numeric AppLovin account id (Account menu, then Go to settings, in ads.axon.ai). Sent with campaignApiKey. | [optional]
**reconnect_account_id** | Option<**String**> | The Zernio id of the AppLovin connection being reconnected (a connection on this profile). The keys sent update that connection, which keeps its identity, instead of creating one: send it to add or replace keys on an existing connection. | [optional]
**report_key** | Option<**String**> | Optional Report Key from the Keys page of your AppLovin account. With it, Zernio syncs AppLovin spend per campaign. | [optional]
**name** | Option<**String**> | Optional display name for the account. | [optional]
**profile_id** | **String** | Your Zernio profile ID | 
**state** | Option<**String**> | Optional state passthrough for the connect flow. | [optional]
**redirect_url** | Option<**String**> | Optional URL to redirect to after a successful connection, echoed back as redirectUrl. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



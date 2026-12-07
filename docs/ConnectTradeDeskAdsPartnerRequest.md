# ConnectTradeDeskAdsPartnerRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**partner_id** | **String** | Trade Desk Partner ID, a short code such as `ptn1234`. Stored and echoed lowercased. | 
**api_token** | **String** | API token of a Trade Desk user with API access to the partner. | 
**ad_account_ids** | Option<**Vec<String>**> | Advertiser ids to keep. Left out or empty, a new connection keeps every advertiser and a reconnect keeps its saved selection. | [optional]
**name** | Option<**String**> | Optional display name for the account. | [optional]
**profile_id** | **String** | Your Zernio profile ID | 
**state** | Option<**String**> | Optional state passthrough for the connect flow. | [optional]
**redirect_url** | Option<**String**> | Optional URL to redirect to after a successful connection, echoed back as redirectUrl. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



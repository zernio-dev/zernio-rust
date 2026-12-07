# WebhookPayloadLeadAccount

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | Zernio id of what received the lead: the connected account (the Facebook account owning the Page, or the Google Ads, LinkedIn Ads or TikTok Ads connection), or for a web lead the tracking site, or the profile for POST /v1/leads. | 
**account_id** | Option<**String**> | Account ID (same as id); canonical field for account filtering. | [optional]
**platform** | **Platform** | The connection platform behind `account.id`: `facebook` (Meta), `googleads`, `linkedinads`, `tiktokads`, or `web` for a tracked website form or POST /v1/leads. (enum: facebook, googleads, linkedinads, tiktokads, web) | 
**profile_id** | Option<**String**> | Profile ID of the account that received the lead. Null when the lead has no profile on record. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



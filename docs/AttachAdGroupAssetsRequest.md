# AttachAdGroupAssetsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Zernio Google Ads connection id. | 
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. | [optional]
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers | [optional]
**sitelinks** | Option<[**Vec<models::GoogleSitelink>**](GoogleSitelink.md)> |  | [optional]
**callouts** | Option<**Vec<String>**> |  | [optional]
**structured_snippets** | Option<[**Vec<models::GoogleStructuredSnippet>**](GoogleStructuredSnippet.md)> |  | [optional]
**call_assets** | Option<[**Vec<models::GoogleCallAsset>**](GoogleCallAsset.md)> |  | [optional]
**images** | Option<**Vec<String>**> | Public image URLs, uploaded to Google as image assets. Landscape 1.91:1 (min 600x314) or square 1:1 (min 300x300), up to 5 MB each. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



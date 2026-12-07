# ListCampaignAssets200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**campaign_id** | Option<**String**> |  | [optional]
**sitelinks** | Option<[**Vec<models::ListCampaignAssets200ResponseSitelinksInner>**](ListCampaignAssets200ResponseSitelinksInner.md)> |  | [optional]
**callouts** | Option<[**Vec<models::ListCampaignAssets200ResponseCalloutsInner>**](ListCampaignAssets200ResponseCalloutsInner.md)> |  | [optional]
**structured_snippets** | Option<[**Vec<models::ListCampaignAssets200ResponseStructuredSnippetsInner>**](ListCampaignAssets200ResponseStructuredSnippetsInner.md)> |  | [optional]
**call_assets** | Option<[**Vec<models::ListCampaignAssets200ResponseCallAssetsInner>**](ListCampaignAssets200ResponseCallAssetsInner.md)> |  | [optional]
**images** | Option<[**Vec<models::ListCampaignAssets200ResponseImagesInner>**](ListCampaignAssets200ResponseImagesInner.md)> |  | [optional]
**business_names** | Option<[**Vec<models::ListCampaignAssets200ResponseBusinessNamesInner>**](ListCampaignAssets200ResponseBusinessNamesInner.md)> | The campaign's business name (Search), with its approval. Usually one. | [optional]
**business_logos** | Option<[**Vec<models::ListCampaignAssets200ResponseBusinessLogosInner>**](ListCampaignAssets200ResponseBusinessLogosInner.md)> | The campaign's business logo (Search), with its approval. Usually one. | [optional]
**other_assets** | Option<[**Vec<models::ListCampaignAssets200ResponseOtherAssetsInner>**](ListCampaignAssets200ResponseOtherAssetsInner.md)> | Every other linked asset, such as logos or promotions Google added automatically. Detach one with DELETE using its campaignAssetResourceName. | [optional]
**cached_at** | Option<**String**> | Time of the cached Google read. Null when no cache was used. | [optional]
**stale** | Option<**bool**> | True when exhausted quota required returning the last successful read. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



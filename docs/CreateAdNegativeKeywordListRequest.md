# CreateAdNegativeKeywordListRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**account_id** | **String** | Zernio SocialAccount id. | 
**ad_account_id** | Option<**String**> | Platform ad account ID (Google customer ID, digits only). Required when the connection has multiple customers. | [optional]
**customer_id** | Option<**String**> | Alias of adAccountId, kept for existing callers | [optional]
**platform** | Option<**Platform**> | Optional courtesy field. The resolved account or campaign determines support; other platforms return 501. (enum: facebook, instagram, tiktok, linkedin, pinterest, google, twitter, openai, reddit) | [optional]
**name** | **String** | Nonempty list name, trimmed before use. | 
**keywords** | Option<[**Vec<models::KeywordEntry>**](KeywordEntry.md)> | Full desired keyword set. Bare strings use broad match. Send [] to clear the list. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



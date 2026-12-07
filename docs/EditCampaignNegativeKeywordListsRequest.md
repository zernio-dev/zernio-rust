# EditCampaignNegativeKeywordListsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**platform** | Option<**Platform**> | Optional courtesy field. The resolved account or campaign determines support; other platforms return 501. (enum: facebook, instagram, tiktok, linkedin, pinterest, google, twitter, openai, reddit) | [optional]
**add** | Option<**Vec<String>**> | Shared negative keyword list ids to attach. Send at least one entry in add or remove. | [optional]
**remove** | Option<**Vec<String>**> | Shared negative keyword list ids to detach. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



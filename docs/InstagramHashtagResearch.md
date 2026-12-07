# InstagramHashtagResearch

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**hashtag** | [**models::ListCampaignResultConversionActions200ResponseConversionActionsInner**](ListCampaignResultConversionActions200ResponseConversionActionsInner.md) |  | 
**top_media** | [**Vec<models::InstagramHashtagMedia>**](InstagramHashtagMedia.md) | The most popular public media carrying the hashtag (Meta's top_media edge). | 
**recent_media** | [**Vec<models::InstagramHashtagMedia>**](InstagramHashtagMedia.md) | Public media carrying the hashtag published in the last 24 hours, newest first (Meta's recent_media edge). | 
**recently_searched_count** | Option<**i32**> | Unique hashtags this account searched in the rolling 7-day window, this one included. Null when Meta does not report it. | 
**weekly_search_limit** | **i32** | Unique hashtags one Instagram account may search in a rolling 7 days. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



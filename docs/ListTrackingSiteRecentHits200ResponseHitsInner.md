# ListTrackingSiteRecentHits200ResponseHitsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** | The hit's event id. | 
**received_at** | **String** |  | 
**event_name** | **String** | Such as `PageView`, `Purchase`, or a name the site pushed. | 
**page_path** | **String** | The page's path, without its query. | 
**pixels** | **Vec<String>** | The ad pixels that fired for this hit. | 
**ad_storage** | **bool** | Whether the visitor allowed ad storage. | 
**bot** | **bool** | Whether the hit came from a bot. | 
**unmapped** | **bool** | An event name the site sent that neither its `customEvents` nor the standard names match. It is recorded but not stored as a conversion or forwarded. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



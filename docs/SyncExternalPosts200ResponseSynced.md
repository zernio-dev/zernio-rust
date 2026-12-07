# SyncExternalPosts200ResponseSynced

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**posts_found** | Option<**i32**> | Posts returned by the platform listing during the on-demand sync | [optional]
**posts_synced** | Option<**i32**> | Stored records this call wrote: new posts and posts whose metadata changed. On LinkedIn personal profiles and the X fallback sync, posts whose metrics were refreshed are counted too. | [optional]
**skipped** | Option<**bool**> | True when the account was synced within the debounce window and no live fetch ran. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



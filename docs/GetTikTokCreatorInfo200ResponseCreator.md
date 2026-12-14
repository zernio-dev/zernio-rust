# GetTikTokCreatorInfo200ResponseCreator

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**nickname** | Option<**String**> | Creator display name | [optional]
**avatar_url** | Option<**String**> | Creator avatar URL | [optional]
**is_verified** | Option<**bool**> | Whether the creator is verified | [optional]
**can_post_more** | Option<**bool**> | False while a recorded restriction blocks publishing now: the last 3 publishes failed with the same account-level error (such as a ban) and the latest was under 24 hours ago. When TikTok itself says the creator cannot post more, the request fails with rate_limited instead. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# GetInboxUnreadCount200ResponseMeta

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**accounts_queried** | Option<**i32**> | Connected messaging accounts the count covers | [optional]
**accounts_skipped** | Option<[**Vec<models::ListInboxConversations200ResponseMetaAccountsSkippedInner>**](ListInboxConversations200ResponseMetaAccountsSkippedInner.md)> | Connected accounts that were not counted: their platform does not support direct messages, or the account is not enabled for them | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



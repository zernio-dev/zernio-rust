# GetAllAccountsHealth200ResponseAccountsInnerMessagingRestriction

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**code** | Option<**i32**> | WhatsApp Cloud API error code. Null on Facebook and Instagram. | [optional]
**subcode** | Option<**i32**> | Meta error subcode. On WhatsApp usually null, except 2593184 with code 10. | [optional]
**message** | Option<**String**> |  | [optional]
**first_seen_at** | Option<**String**> |  | [optional]
**last_seen_at** | Option<**String**> |  | [optional]
**paused_until** | Option<**String**> | When held automation DMs are next retried. Null when nothing is held. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



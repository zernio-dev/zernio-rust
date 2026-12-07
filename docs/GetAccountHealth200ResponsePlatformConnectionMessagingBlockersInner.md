# GetAccountHealth200ResponsePlatformConnectionMessagingBlockersInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**entity_type** | Option<**String**> | Meta entity the reason is on (for example PHONE_NUMBER, WABA, BUSINESS) | [optional]
**can_send_message** | Option<**String**> | That entity's state (LIMITED or BLOCKED) | [optional]
**code** | Option<**i32**> | Meta error code. `null` for an `additional_info` line. | [optional]
**description** | Option<**String**> | Meta's error description, or the `additional_info` line as Meta wrote it | [optional]
**possible_solution** | Option<**String**> | Meta's suggested fix, when it gives one | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



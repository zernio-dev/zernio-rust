# UpdateImessageSenderRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**display_name** | Option<**String**> |  | [optional]
**contact** | Option<[**models::UpdateImessageSenderRequestContact**](UpdateImessageSenderRequestContact.md)> |  | [optional]
**call_forwarding_number** | Option<**String**> | E.164 number (leading +) that calls to this sender ring through to, in the same country as the sender. null turns forwarding off. | [optional]
**auto_presence** | Option<**AutoPresence**> | What a contact sees as soon as their message arrives: off (nothing), read, or typing, which also marks the conversation read. (enum: off, read, typing) | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



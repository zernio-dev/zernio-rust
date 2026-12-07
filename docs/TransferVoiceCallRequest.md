# TransferVoiceCallRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**to** | **String** | +E164 phone number (tel: prefix optional) or a sip: URI. wss:// is not a valid transfer target. | 
**caller_id** | Option<**CallerId**> | Caller ID shown on the transfer leg. `business` is your own number. `caller` is the original caller's number, for inbound calls only. The carrier may refuse `caller` on some routes: you get a 422, then retry with `business`. (enum: business, caller) | [optional][default to Business]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



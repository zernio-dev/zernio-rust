# ListSipTrunks200ResponseTrunksInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**label** | Option<**String**> |  | [optional]
**sip_host** | Option<**String**> |  | [optional]
**sip_port** | Option<**i32**> |  | [optional]
**transport** | Option<**Transport**> |  (enum: tls, tcp, udp) | [optional]
**termination** | Option<[**models::ListSipTrunks200ResponseTrunksInnerTermination**](ListSipTrunks200ResponseTrunksInnerTermination.md)> |  | [optional]
**numbers_attached** | Option<**i32**> |  | [optional]
**outbound_status** | Option<**OutboundStatus**> | Whether the trunk can place outbound calls. paused_billing: billing is stopped on the paying account (empty balance, overdue payment or account hold); outbound resumes once that is cleared. disabled: switched off by Zernio support. Null when it could not be read. Inbound calls ring in every state. (enum: active, paused_billing, disabled, ) | [optional]
**created_at** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



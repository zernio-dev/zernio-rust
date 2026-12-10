# WebhookPayloadWhatsAppAccountHealthUpdatedHealth

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**source** | **Source** | `status_check` is Zernio's periodic read of every number (each number about every 16 hours). `number_info` is a live read of the number's info through the API. (enum: status_check, number_info) | 
**changed** | **Vec<Changed>** | Which parts of the health changed in this event. (enum: send_block, phone_status, inbound) | 
**send_blocked** | **bool** | True when Meta blocks the number from starting new conversations (`health_status.can_send_message` is BLOCKED). A limited number is not blocked. | 
**previous_send_blocked** | **bool** |  | 
**send_block_reasons** | **Vec<String>** | The reasons Meta gives for the block. Empty when the number is not blocked. | 
**send_block_solution** | Option<**String**> | Meta's suggested fix for the block. Null when the number is not blocked or Meta gives none. | 
**phone_status** | Option<**String**> | The number's status on Meta, for example CONNECTED, FLAGGED, RESTRICTED, BANNED, DISCONNECTED. | 
**previous_phone_status** | Option<**String**> |  | 
**inbound_reaches_zernio** | **bool** | False when Meta reports that incoming messages for this number no longer reach Zernio's app. | 
**previous_inbound_reaches_zernio** | **bool** |  | 
**display_phone_number** | Option<**String**> |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



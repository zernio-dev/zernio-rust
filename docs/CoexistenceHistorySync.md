# CoexistenceHistorySync

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | Option<**Status**> | - `requested`: Meta accepted the request and has not finished sending history yet, which can take a while. - `imported`: Meta finished sending chat history to this account, including history a reconnect kept. - `declined`: the business chose not to share its chat history in Meta's window. - `already_synced`: Meta refused the request because an earlier connection already used the number's one history share. Disconnecting inside the WhatsApp Business app (Settings > Account > Business Platform), then connecting again gets a new import. - `refused`: Meta refused it for another reason.  (enum: requested, imported, declined, already_synced, refused) | [optional]
**request_id** | Option<**String**> | The id of the last history request Meta accepted, kept across reconnects. Quote it in a Meta support case. | [optional]
**refused_at** | Option<**String**> | When Meta refused the latest request. Null when it was accepted. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



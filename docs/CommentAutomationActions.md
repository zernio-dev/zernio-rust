# CommentAutomationActions

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**like_comment** | Option<**bool**> | Like the comment as the account. Facebook always; Instagram only for accounts connected through Facebook Login and allowlisted for likes while Meta reviews the permission. Otherwise the like is skipped and logged. | [optional]
**hide_comment** | Option<**bool**> | Hide the comment once the first DM has been attempted, so the private reply is never sent to an already hidden comment. | [optional]
**send_checkout** | Option<[**models::CommentAutomationSendCheckoutAction**](CommentAutomationSendCheckoutAction.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



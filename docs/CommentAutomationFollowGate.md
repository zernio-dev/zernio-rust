# CommentAutomationFollowGate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**message** | Option<**String**> | Confirmation DM sent when whenUnknown=verify or tapToUnlock=true. The default copy asks for a follow under whenUnknown=verify and only for the tap under tapToUnlock. | [optional]
**button_label** | Option<**String**> | Confirm button label. Defaults to \"I'm following\" (whenUnknown=verify) or \"Unlock\" (tapToUnlock). | [optional]
**profile_button_label** | Option<**String**> | Optional. When set, the follow gate DM and the not-following message with the confirm button also carry a URL button with this label that opens the connected Instagram account's profile. Omit for the confirm button only. Instagram only. | [optional]
**not_following_message** | Option<**String**> | Sent to a commenter we know does not follow (followerStatus=follower), and after a confirm tap that does not unlock the DM.  - When following would unlock it, the message carries the confirm button so they can re-check once they follow. Above 640 characters it goes out as plain text without the button. - Omit to stay silent on a keyword comment. A confirm tap always gets an answer (a default message is used).  | [optional]
**not_following_button_label** | Option<**String**> | Optional. Labels the confirm button on the not-following messages (the one sent to a known non-follower and every one after a tap that does not unlock the DM), so it can read differently from the first gate DM's `buttonLabel`, e.g. \"I followed\". Omit to use `buttonLabel` on every message. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



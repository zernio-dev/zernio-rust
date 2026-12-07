# GetInboxPostComments200ResponseCommentsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**message** | Option<**String**> |  | [optional]
**created_time** | Option<**String**> |  | [optional]
**from** | Option<[**models::GetInboxPostComments200ResponseCommentsInnerFrom**](GetInboxPostComments200ResponseCommentsInnerFrom.md)> |  | [optional]
**like_count** | Option<**i32**> |  | [optional]
**reply_count** | Option<**i32**> | The platform's own reply count, which includes hidden and deleted replies. Can exceed replies[].length even when repliesHasMore is false or absent. | [optional]
**platform** | Option<**String**> | The platform this comment is from | [optional]
**url** | Option<**String**> | Direct link to the comment on the platform (if available) | [optional]
**replies** | Option<**Vec<serde_json::Value>**> |  | [optional]
**replies_has_more** | Option<**bool**> | Facebook and Instagram. True when replies[] does not hold the comment's full reply thread: Facebook caps it at 10, Instagram at the first page Meta returns (25).  Fetch the rest by passing the comment id as the `commentId` query parameter to GET /v1/inbox/comments/{postId} (or, for backwards compatibility, as `postId`).  On Instagram, `replyCount` counts only the replies carried in replies[], so read this flag (not `replyCount`) to know whether the thread is complete.  Absent (not false) on every other platform, except with view=summary, where it is also true on any comment whose `replyCount` is higher than the replies it carries (nested replies are cut to 3 there).  | [optional]
**can_reply** | Option<**bool**> | Whether this comment can be replied to. Always present. | [optional]
**can_delete** | Option<**bool**> | Whether DELETE is expected to work on this comment. True for the account's own comments, and for anyone's comment on Facebook, Instagram, YouTube and LinkedIn organization accounts. On TikTok, TikTok's own flag decides. False does not block the call: the platform decides. Always present. | [optional]
**can_hide** | Option<**bool**> | Whether hide is supported for this comment's platform (Facebook, Instagram, Threads, X, TikTok). It does not check each comment: X needs a conversation started by the account, and Threads only hides top-level replies. Always present. | [optional]
**can_like** | Option<**bool**> | Whether this comment can be liked (Facebook, X, Bluesky, Reddit, LinkedIn, TikTok). Always present. | [optional]
**is_hidden** | Option<**bool**> | Whether the comment is currently hidden. On Instagram accounts connected through Facebook Login, Meta leaves hidden comments (and their replies) out of the list entirely, so they never appear with isHidden true; Instagram Login accounts and Facebook Pages return them with isHidden true. | [optional]
**is_liked** | Option<**bool**> | Whether the connected account has liked this comment. Read on Facebook, Bluesky, Reddit and TikTok only. On every other platform (Instagram, X, LinkedIn, Threads, YouTube and the rest) it is never true, even for comments the account liked, so treat false or a missing value there as unknown. | [optional]
**attachment** | Option<[**models::CommentAttachment**](CommentAttachment.md)> | The comment's media, whenever the platform returns one (replies included). Supported on Facebook, TikTok, X, Threads and Bluesky; absent when the comment has no media and on every other platform. See CommentAttachment for each platform's `type` values. | [optional]
**like_uri** | Option<**String**> | Bluesky like URI for unliking | [optional]
**cid** | Option<**String**> | Bluesky content identifier | [optional]
**parent_id** | Option<**String**> | ID of the parent comment.  - Facebook and Instagram: present on entries inside replies[]; omitted on top-level entries. - X: present inside replies[] and on top-level entries, where it holds the ID of the post replied to. - Every other platform: omitted; the parent relationship is expressed only through replies[] nesting.  When omitted, the key is absent, not null. | [optional]
**root_uri** | Option<**String**> | Bluesky root post URI | [optional]
**root_cid** | Option<**String**> | Bluesky root post CID | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



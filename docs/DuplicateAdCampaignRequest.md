# DuplicateAdCampaignRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**platform** | **Platform** |  (enum: facebook, instagram, tiktok, linkedin, google) | 
**deep_copy** | Option<**bool**> | Copy child ad sets + ads + creatives + targeting | [optional][default to true]
**status_option** | Option<**StatusOption**> | ACTIVE = launch the clone immediately (spends the moment LinkedIn approves it). PAUSED = clone stays DRAFT, safe default. Google only accepts PAUSED. INHERITED_FROM_SOURCE = mirror each entity's source status per-entity. Duplicating an ACTIVE campaign this way starts a second front of spend.  (enum: ACTIVE, PAUSED, INHERITED_FROM_SOURCE) | [optional][default to Paused]
**start_time** | Option<**String**> | Reschedule the copied hierarchy's start (ISO 8601). TikTok defaults to a start a few minutes after the copy.  - Meta and TikTok: a value without an offset (`YYYY-MM-DD`, `YYYY-MM-DD HH:MM:SS` or `YYYY-MM-DDTHH:MM:SS`) is read in the ad account timezone. - LinkedIn: ad accounts carry no timezone, so it is read as UTC. - Google: the date is used as a whole day in the customer timezone. | [optional]
**end_time** | Option<**String**> | Reschedule the copied hierarchy's end, read like `startTime`; a date-only end runs to 23:59:59 local. Defaults to the source's end.  On LinkedIn each copied campaign keeps the end date of its original. If the original has none, or it is before the copy starts, the copy gets the group's end date, or none if the group has none.  If the group's end date is before the start too, send `endTime`, otherwise the copy is refused. | [optional]
**rename_strategy** | Option<**RenameStrategy**> | Meta's native `rename_strategy` values:  - `DEEP_RENAME`: renames the copied campaign and every copied child (ad sets, ads) with `renamePrefix` / `renameSuffix`. - `ONLY_TOP_LEVEL_RENAME`: renames only the copied campaign; children keep their source names. - `NO_RENAME`: keeps every source name. Google returns 400, since its campaign names are unique per account.  With no rename option at all, Meta appends its own ` - Copy` suffix; LinkedIn defaults to `DEEP_RENAME` (its campaign group and campaigns are renamed). Ignored on TikTok, where `renamePrefix` / `renameSuffix` apply to every copied object.  (enum: DEEP_RENAME, ONLY_TOP_LEVEL_RENAME, NO_RENAME) | [optional]
**rename_prefix** | Option<**String**> | Text prepended to each renamed object's name. | [optional]
**rename_suffix** | Option<**String**> | Text appended to each renamed object's name. On LinkedIn and Google an omitted suffix defaults to ` (Copy)` when no prefix is sent. | [optional]
**sync_after** | Option<**bool**> | Trigger ads discovery on the owning account after the copy succeeds | [optional][default to true]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



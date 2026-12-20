# ApiKey

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**name** | Option<**String**> |  | [optional]
**key_preview** | Option<**String**> |  | [optional]
**expires_at** | Option<**String**> |  | [optional]
**created_at** | Option<**String**> |  | [optional]
**key** | Option<**String**> | Returned only once, on creation | [optional]
**scope** | Option<**Scope**> | 'full' grants access to all profiles, 'profiles' restricts to specific profiles (enum: full, profiles) | [optional][default to Full]
**profile_ids** | Option<[**Vec<models::ApiKeyProfileIdsInner>**](ApiKeyProfileIdsInner.md)> | Profiles this key can access (populated with name and color). Only present when scope is 'profiles'. | [optional]
**can_create_profiles** | Option<**bool**> | Additional creation permission for keys limited to selected profiles. Full-access keys do not need this permission. | [optional]
**deleted_profile_count** | Option<**i32**> | Listed keys only. How many of the profiles this key is limited to were deleted: they are left out of profileIds but still limit the key, so a key with scope 'profiles' and an empty profileIds reaches no profile. | [optional]
**permission** | Option<**Permission**> | 'read-write' allows all operations, 'read' restricts to GET requests only (enum: read-write, read) | [optional][default to ReadWrite]
**disabled_resource_groups** | Option<**Vec<DisabledResourceGroups>**> | Resource groups this key can NOT access (opt-out denylist). Absent or empty means legacy full access. Each operation's group is published as x-resource-group.  A key with any group disabled is a restricted key (zrk_ prefix) and can never manage API keys, invites, or member identity.  With 'messages' disabled, the key cannot read or send direct messages through any API surface. It also cannot create or edit a webhook subscription broader than itself: no subscribing to, test-firing, redelivering, or reading delivery logs for message events.  Subscriptions created earlier, from the dashboard, or with a full-access key keep delivering whatever their own `disabledResourceGroups` allows. To restrict an existing integration end to end, restrict the subscription too.  OAuth connector tokens (AI assistants and MCP clients) resolve against the same registry, but their groups are not settable yet: treat an authorized connector as full access.  (enum: publishing, engagement, messages, contacts, analytics, ads, telephony, accounts, billing, webhooks, commerce, creator_campaigns, money, calendar, files) | [optional]
**created_by** | Option<[**models::ApiKeyCreatedBy**](ApiKeyCreatedBy.md)> |  | [optional]
**is_active** | Option<**bool**> | Whether the key can currently authenticate requests. | [optional]
**revoked_reason** | Option<**RevokedReason**> | Why the key was revoked, or null if not revoked. (enum: user, left, removed, admin, security, ) | [optional]
**revoked_at** | Option<**String**> | Timestamp when the key was revoked, or null if not revoked. | [optional]
**revoked_by** | Option<[**models::ApiKeyRevokedBy**](ApiKeyRevokedBy.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



# CreateInviteTokenRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**scope** | **Scope** | 'all' grants access to all profiles, 'profiles' restricts to specific profiles (enum: all, profiles) | 
**profile_ids** | Option<**Vec<String>**> | Required if scope is 'profiles'. Array of profile IDs to grant access to. | [optional]
**role** | Option<**Role**> | Org role granted to the invitee. Defaults to 'member'.  - 'admin': manages the team (invite/remove members, change roles and access) and billing, but not ownership transfer or account deletion. - 'billing_admin' (displayed as Billing Manager): manages billing only. - 'viewer': a read-only member who can view everything in their profile scope but cannot perform any content mutation (publish, edit, delete, connect accounts). - 'approver': sees only the posts and calendar of their profile scope and approves or rejects posts in `pending_approval` there (`POST /v1/posts/{postId}/review`). Every other write is refused with 403, and so are reads outside publishing and accounts. Approvers are free: billing is per connected account, never per member.  (enum: admin, member, billing_admin, viewer, approver) | [optional][default to Member]
**disabled_resource_groups** | Option<**Vec<DisabledResourceGroups>**> | Resource groups the invitee may not use once they join (the same groups as restricted API keys). Omitted or empty means full access.  Their dashboard hides those sections, and every API request into a disabled group, with any credential they hold, is refused with 403. Groups the caller lacks themselves are always added.  (enum: publishing, engagement, messages, contacts, analytics, ads, telephony, accounts, billing, webhooks, commerce) | [optional]
**read_only** | Option<**bool**> | Deprecated. Use role 'viewer' instead. When true, the invite is created with role 'viewer'. Cannot be combined with role 'billing_admin', 'admin' or 'approver'. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)



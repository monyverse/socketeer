<!-- 453ae25f-431f-40aa-8797-024f3e65a7d1 9a40ac51-744c-4c50-a510-47d330dee28d -->
# Fix Management API Authentication and Authorization

## Problem Analysis

The Orbitex backend is rejecting Admin API requests because:

1. **AdminAbility and UserAbility classes are missing** - Referenced in `app/api/api_v2/helpers.rb` lines 12, 15, 24, 27 but not defined
2. **CanCanCan authorization is not configured** - The project uses `cancancan` gem but the ability classes don't exist
3. **JWT authentication works** but fails at authorization check in `admin_authorize!` helper

## Solution Steps

### 1. Create AdminAbility Class

**File:** `app/models/admin_ability.rb`

Implement CanCanCan ability class that:

- Loads permissions from `config/abilities.yml` (already exists with proper role definitions)
- Maps user roles (superadmin, admin, technical, accountant, compliance, support) to permissions
- Defines `manage`, `read`, `create`, `update` abilities for each model based on role
- Uses the `admin_permissions` section from `abilities.yml`

Key implementation:

```ruby
class AdminAbility
  include CanCan::Ability
  
  def initialize(user)
    return unless user
    
    permissions = Ability.admin_permissions[user.role.to_s]
    return unless permissions
    
    # Map YAML permissions to CanCanCan abilities
    permissions.each do |action, models|
      case action.to_s
      when 'manage'
        models.each { |model| can :manage, resolve_model(model) }
      when 'read'
        models.each { |model| can :read, resolve_model(model) }
      # ... handle create, update actions
      end
    end
  end
end
```

### 2. Create UserAbility Class

**File:** `app/models/user_ability.rb`

Implement user-facing ability class that:

- Loads permissions from `user_permissions` section of `abilities.yml`
- Handles user API authorization (account, market, orders endpoints)
- Most roles have `manage: all` for user API

### 3. Fix JWT Token Validation

**File:** `config/initializers/jwt.rb` (line 4)

Currently has `verify_expiration: false` for testing. Change to:

```ruby
verify_expiration: true
```

### 4. Ensure JWT Configuration is Correct

**File:** `config/application.yml` (lines 15-20)

Verify JWT settings point to correct Orbisigner public key:

- JWT_PUBLIC_KEY_PATH: Points to orbisigner's rsa-key.pub
- JWT_ALGORITHM: RS256
- JWT_ISSUER: orbisigner
- JWT_AUDIENCE: orbitex

### 5. Test Authentication Flow

**Test with superadmin credentials:**

1. Login to Orbisigner: `superadmin@orbitex.com` / `SuperAdmin2025!@#$%^&*()`
2. Get JWT token from Orbisigner `/api/v2/identity/sessions` endpoint
3. Use token to call Orbitex Admin API: `GET http://localhost:3333/api/api_v2/admin/orders`
4. Token should be validated and user should have full admin permissions

**Test with regular user:**

1. Login: `trader@demo.orbitex.com` / `Trader123!@#$%^&*()`
2. Get JWT token
3. Call User API: `GET http://localhost:3333/api/api_v2/market/orders` (should work)
4. Call Admin API: `GET http://localhost:3333/api/api_v2/admin/orders` (should fail with 403)

### 6. Add Authorization Helper Method

**File:** `app/api/api_v2/helpers.rb`

The `admin_authorize!` method (lines 9-19) already exists and calls `AdminAbility.new(current_user).authorize!`. This will work once AdminAbility class is created.

### 7. Verify Member.from_payload Mapping

**File:** `app/models/member.rb` (lines 161-174)

Ensure JWT payload fields map correctly:

- `uid` → member.uid
- `email` → member.email  
- `role` → member.role (superadmin, admin, technical, etc.)
- `level` → member.level
- `state` → member.state
- `username` → member.username

Current implementation looks correct.

## Files to Create/Modify

**Create:**

- `app/models/admin_ability.rb` - Admin authorization logic
- `app/models/user_ability.rb` - User authorization logic

**Modify:**

- `config/initializers/jwt.rb` - Re-enable expiration verification
- `config/application.yml` - Verify JWT configuration (already correct)

## Expected Outcome

After implementation:

- Superadmin can access all Admin API endpoints
- Admin role can access all Admin API endpoints
- Technical, accountant, compliance, support roles have limited Admin API access per `abilities.yml`
- Regular members (trader role) can only access User API endpoints
- JWT tokens from Orbisigner are properly validated and user roles are enforced

### To-dos

- [ ] Create AdminAbility class with CanCanCan integration loading permissions from abilities.yml
- [ ] Create UserAbility class for user API authorization
- [ ] Re-enable JWT token expiration verification in jwt.rb initializer
- [ ] Test superadmin authentication and Admin API access
- [ ] Test regular user authentication and verify they cannot access Admin API
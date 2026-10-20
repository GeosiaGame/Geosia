# Common game data types exchanged over the wire.
@0xa5e994c4ed48b34c;

using Rust = import "rust.capnp";
$Rust.parentModule("schemas");

struct Option @0x8ba1c86d2c77fb36 (T) {
    union {
        some @0 :T;
        none @1 :Void;
    }
}

enum SimpleResult @0xf2cf75f0aa0b023f {
    err @0;
    ok @1;
}

struct Result @0x8f3f5259477b8021 (Ok, Err) {
    union {
        ok @0 :Ok;
        err @1 :Err;
    }
}

struct Version @0x838ff703b6e691c4 {
    # SemVer: https://semver.org/
    major @0 :UInt32;
    minor @1 :UInt32;
    patch @2 :UInt32;
    prerelease @3 :Text;
    build @4 :Text;
}

struct Uuid @0xad396073ac7dea91 {
    low @0 :UInt64;
    high @1 :UInt64;
}

# Simple math types
struct IVec2 @0x82293be591f48c52 {
    x @0 :Int32;
    y @1 :Int32;
}

struct IVec3 @0x8656ec7ddc60888e {
    x @0 :Int32;
    y @1 :Int32;
    z @2 :Int32;
}

struct I64Vec2 @0xf5a1c5adf2c416d4 {
    x @0 :Int64;
    y @1 :Int64;
    z @2 :Int64;
}

struct I64Vec3 @0x928035efab755766 {
    x @0 :Int64;
    y @1 :Int64;
    z @2 :Int64;
}

struct Vec2 @0xa6a42c0dee272cb9 {
    x @0 :Float32;
    y @1 :Float32;
}

struct Vec3 @0xed69b4c78460e1c0 {
    x @0 :Float32;
    y @1 :Float32;
    z @2 :Float32;
}

struct WorldPos @0x95549819dde82ce9 {
    chunkX @0 :Int32;
    chunkY @1 :Int32;
    chunkZ @2 :Int32;
    x @3 :Float32;
    y @4 :Float32;
    z @5 :Float32;
}

struct Quat @0xfab98c6be0936a7d {
    x @0 :Float32;
    y @1 :Float32;
    z @2 :Float32;
    w @3 :Float32;
}

# Named registry-related types
struct RegistryName @0xbbde17bbe6af716a {
    ns @0 :Text;
    key @1 :Text;
}

struct RegistryIdMappingBundle @0xe1c96c086209943d {
    # Inlined RegistryName for efficiency
    # All lists must have equal length
    nss @0 :List(Text);
    keys @1 :List(Text);
    ids @2 :List(UInt32); # NonZero
}

# The bootstrap data package to set up all client-side data for the connection.
struct GameBootstrapData @0xb0778941893c57e5 {
    # Stable UUID of the server's universe, used for identifying unique server "savefiles".
    universeId @0 :Uuid;
    # Name->ID mappings for the block registry.
    blockRegistry @1 :RegistryIdMappingBundle;
    # Name->ID mappings for the biome registry.
    biomeRegistry @2 :RegistryIdMappingBundle;
    # Name->ID mappings for the decorator registry.
    decoratorRegistry @3 :RegistryIdMappingBundle;
    # Name->ID mappings for the entity registry.
    entityRegistry @4 :RegistryIdMappingBundle;
}

struct FullChunkData @0xa04dfbd30fa7c6d6 {
    # Revision number of the chunk, used by MutWatcher deserialization.
    revision @0 :UInt64;
    blockPalette @1 :List(UInt64);
    blockData @2 :List(UInt16);
}

# Action Data
# TODO: Rename
struct PositionData @0xa13feaa2172e9f33 {
    position @0 :IVec3;
    offset @1 :Vec3;
    look @2 :Vec3;
}

struct BlockAction @0xae95dc0853d499df {
    union {
        placeBlock :group {
            # should eventually contain information on what is being placed
            unused @0 :Void;
        }
        breakBlock :group {
            # not used
            unused @1 :Void;
        }
    }
}

struct EntitySpawnData @0xcf0a95c55d3aec8a {
    # The (network) UUID of the entity being spawned
    nid @0 :Uuid;
    # The registry ID of the entity being spawned
    registryId @1 :UInt32;
    # The serialized custom data of the entity
    serialized @2 :List(UInt8);
}

struct EntityUpdateData @0xa28060c8c0e35cc9 {
    # The (network) UUID of the entity being updated
    nid @0 :Uuid;
    # The serialized custom delta data of the entity
    serialized @1 :List(UInt8);
}

# Storage for arbitrary component data making up an in-game entity.
struct EntityComponents @0xb930afb8e69235e6 {
    components @0 :List(EntityComponent);
}

struct EntityComponent @0x9498e1200e81c4df {
    union {
        transform @0 :EntityTransformComponent;
        avatar @1 :EntityAvatarComponent;
        dummy @2 :EntityDummyComponent;
    }
}

struct EntityTransformComponent @0x93d09af64a350c35 {
    position @0 :WorldPos;
    rotation @1 :Quat;
    scale @2 :Vec3;
}

struct EntityAvatarComponent @0xfa93c0f187d98679 {
    accountId @0 :Uuid;
    characterId @1 :Uuid;
}

# TODO: temporary component to avoid exhaustive match warnings, remove when a third component is added
struct EntityDummyComponent @0x85dc4ff77236d621 {}

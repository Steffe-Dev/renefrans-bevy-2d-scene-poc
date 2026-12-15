use bevy_procedural_tilemaps::prelude::*;

pub struct TerrainSockets {
    pub base: BaseLayerSockets,
    pub void: Socket,
    pub platform: PlatformLayerSockets,
    pub props: PropsLayerSockets,
}

pub struct BaseLayerSockets {
    pub layer_up: Socket,
    pub layer_down: Socket,
    pub material: Socket,
}

pub struct PlatformLayerSockets {
    pub layer_up: Socket,
    pub layer_down: Socket,
    pub material: Socket,
    pub void_and_platform: Socket,
    pub platform_and_void: Socket,
    pub ground_up: Socket,
}

pub struct PropsLayerSockets {
    pub layer_up: Socket,
    pub layer_down: Socket,
    pub props_down: Socket,
}

pub fn create_sockets(socket_collection: &mut SocketCollection) -> TerrainSockets {
    let mut new_socket = || -> Socket { socket_collection.create() };

    let sockets = TerrainSockets {
        void: new_socket(),
        base: BaseLayerSockets {
            layer_up: new_socket(),
            layer_down: new_socket(),
            material: new_socket(),
        },
        platform: PlatformLayerSockets {
            layer_up: new_socket(),
            layer_down: new_socket(),
            material: new_socket(),
            void_and_platform: new_socket(),
            platform_and_void: new_socket(),
            ground_up: new_socket(),
        },
        props: PropsLayerSockets {
            layer_up: new_socket(),
            layer_down: new_socket(),
            props_down: new_socket(),
        },
    };
    sockets
}

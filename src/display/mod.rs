use bevy::prelude::*;

pub struct DisplayPlugin;

impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, convert_to_meshes);
    }
}

fn convert_to_meshes(
    query: Query<(Entity, &DisplayedMesh, &DisplayColor)>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for e in &query {
        println!("converting to a real mesh...");
        commands
            .entity(e.0)
            .insert((
                Mesh3d(match e.1 {
                    DisplayedMesh::Sphere => meshes.add(Sphere::new(1.0)),
                    DisplayedMesh::Plane => meshes.add(Plane3d::new(Vec3::Y, Vec2::ONE)),
                    DisplayedMesh::Cube => meshes.add(Cuboid::new(1.0, 1.0, 1.0)),
                }),
                MeshMaterial3d(materials.add(e.2.0)),
            ))
            .remove::<(DisplayedMesh, DisplayColor)>();
    }
}

#[derive(Component)]
#[require(DisplayColor)]
pub enum DisplayedMesh {
    Sphere,
    Plane,
    Cube,
}

#[derive(Component)]
pub struct DisplayColor(Color);

impl Default for DisplayColor {
    fn default() -> Self {
        Self(Color::WHITE)
    }
}

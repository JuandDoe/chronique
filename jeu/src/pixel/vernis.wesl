// La toute dernière passe : chaque pixel de la fenêtre prend la teinte la plus proche de la palette, sans tramage. Ce sont ses paliers qui dessinent les halos.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(1) var table: texture_3d<f32>;

// Les cases de la table, moins une : `COTE`, dans `palette.rs`.
const CASES: f32 = 51.0;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = clamp(textureLoad(image, vec2<i32>(in.position.xy), 0).rgb, vec3(0.0), vec3(1.0));
    let vu = select(1.055 * pow(c, vec3(1.0 / 2.4)) - 0.055, 12.92 * c, c <= vec3(0.0031308));
    return vec4(textureLoad(table, vec3<i32>(vu * CASES + 0.5), 0).rgb, 1.0);
}

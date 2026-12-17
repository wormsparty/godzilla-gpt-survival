import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> style: vec4<f32>;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) front: bool) -> FragmentOutput {
    let surface = pbr_input_from_standard_material(in, front);
    let lit = apply_pbr_lighting(surface);
    let luma = vec3<f32>(0.2126, 0.7152, 0.0722);
    let albedo = max(dot(surface.material.base_color.rgb, luma), 0.012);
    let light = dot(lit.rgb, luma) / albedo;
    // Narrow shoulders between four values soften a moving light boundary.
    let band = 0.13 + 0.39 * smoothstep(0.26, 0.32, light)
        + 0.64 * smoothstep(0.73, 0.84, light) + 1.05 * smoothstep(1.48, 1.63, light);
    var rgb = lit.rgb * 0.27 + lit.rgb * (0.73 * band / max(light, 0.08));

    @if(VERTEX_UVS_A) {
        // Mesh UVs keep marks attached to moving limbs. Fade below pixel scale.
        if style.x > 0.5 {
            let uv = in.uv * vec2<f32>(82.0, 54.0);
            let stroke = uv.y + uv.x * 0.62;
            let width = fwidth(stroke);
            let ink = (1.0 - smoothstep(0.07, 0.13 + width, abs(fract(stroke) - 0.5)))
                * (1.0 - smoothstep(0.23, 0.52, width));
            let dots = (1.0 - smoothstep(0.1, 0.24, length(fract(uv) - 0.5)))
                * (1.0 - smoothstep(0.18, 0.45, length(fwidth(uv))));
            rgb *= 1.0 - 0.39 * ink * (1.0 - smoothstep(0.5, 1.1, light))
                - 0.24 * dots * smoothstep(0.3, 0.6, light) * (1.0 - smoothstep(1.0, 1.6, light));
        }
    }
    // Rim and ink line on rounded silhouettes. Keep lamps and warning paint intact.
    let facing = abs(dot(surface.N, surface.V));
    let rim = smoothstep(0.09, 0.16, facing) * (1.0 - smoothstep(0.16, 0.25, facing));
    rgb = rgb * mix(1.0, smoothstep(0.065, 0.115, facing), 0.91 * style.y)
        + vec3<f32>(0.63, 0.46, 0.27) * rim * style.y;
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(surface, vec4<f32>(mix(lit.rgb, rgb, style.z), lit.a));
    return out;
}

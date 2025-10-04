#version 460 core
out vec4 FragColor;
in vec2 texcoo;
uniform sampler2D texture1;
uniform sampler2D texture2;
void main() {
    FragColor = mix(texture(texture1, texcoo), texture(texture2, texcoo), 0.8);
}
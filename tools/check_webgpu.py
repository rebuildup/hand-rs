"""Exercise the WGSL layout in a headless Chromium with software WebGPU."""
from base64 import b64encode
from pathlib import Path
import sys
from tempfile import TemporaryDirectory
from playwright.sync_api import sync_playwright
from hand_native import Model

draw = """async ([source, vertices, indices]) => {
    const adapter = await navigator.gpu.requestAdapter();
    const device = await adapter.requestDevice();
    device.pushErrorScope('validation');
    const module = device.createShaderModule({code: source});
    const pipeline = await device.createRenderPipelineAsync({
        layout: 'auto',
        vertex: {module, entryPoint:'vs_main', buffers: [{arrayStride:40, attributes:[
            {shaderLocation:0, offset:0, format:'float32x3'},
            {shaderLocation:1, offset:12, format:'float32x3'},
            {shaderLocation:2, offset:24, format:'float32x4'}]}]},
        fragment: {module, entryPoint:'fs_main', targets:[{format:'rgba8unorm'}]},
        primitive: {cullMode:'back'}
    });
    function buffer(data, usage) {
        const b = device.createBuffer({size:data.byteLength, usage: usage | GPUBufferUsage.COPY_DST});
        device.queue.writeBuffer(b,0,data);
        return b;
    }
    const bytes = s => Uint8Array.from(atob(s), c => c.charCodeAt(0));
    const index = bytes(indices);
    const camera = buffer(new Float32Array([
        1/135,0,0,0, 0,1/135,0,0, 0,0,-1/600,0, 0,-0.6,0.5,1,
        1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1
    ]),GPUBufferUsage.UNIFORM);
    const texture = device.createTexture({size:[256,256],format:'rgba8unorm',
        usage: GPUTextureUsage.RENDER_ATTACHMENT | GPUTextureUsage.COPY_SRC});
    const cmd = device.createCommandEncoder();
    const pass = cmd.beginRenderPass({colorAttachments:[{view:texture.createView(),
        loadOp:'clear',clearValue:[0,0,0,0],storeOp:'store'}]});
    pass.setPipeline(pipeline);
    pass.setBindGroup(0,device.createBindGroup({layout:pipeline.getBindGroupLayout(0),
        entries:[{binding:0,resource:{buffer:camera}}]}));
    pass.setVertexBuffer(0,buffer(bytes(vertices), GPUBufferUsage.VERTEX));
    pass.setIndexBuffer(buffer(index,GPUBufferUsage.INDEX),'uint32');
    pass.drawIndexed(index.byteLength/4);
    pass.end();
    const output = device.createBuffer({size:256*256*4,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST});
    cmd.copyTextureToBuffer({texture},{buffer:output,bytesPerRow:1024},[256,256]);
    device.queue.submit([cmd.finish()]);
    const error = await device.popErrorScope();
    if(error) throw Error(error.message);
    await output.mapAsync(GPUMapMode.READ);
    const pixels = new Uint8Array(output.getMappedRange());
    return pixels.filter((x,i)=>i%4===3 && x===255).length;
}"""

if __name__ == '__main__':
    source = (Path(__file__).resolve().parents[1] / 'shaders' / 'hand.wgsl').read_text()
    with Model(1) as model:
        hand = model.sample('wave', 1.05)['right']
    data = [source, b64encode(hand.vertices).decode(), b64encode(hand.indices).decode()]
    with sync_playwright() as p, TemporaryDirectory() as tmp:
        browser = p.chromium.launch(executable_path=sys.argv[1], headless=True, args=[
            '--enable-unsafe-webgpu', '--enable-unsafe-swiftshader', '--use-angle=swiftshader',
            '--enable-features=Vulkan', '--use-vulkan=swiftshader'])
        tab = browser.new_page()
        blank = Path(tmp) / 'test.html'
        blank.write_text('<title>WebGPU</title>')
        tab.goto(blank.as_uri())
        covered = tab.evaluate(draw, data)
        print('WebGPU covered pixels:', covered)
        assert 4000 < covered < 40000
        browser.close()

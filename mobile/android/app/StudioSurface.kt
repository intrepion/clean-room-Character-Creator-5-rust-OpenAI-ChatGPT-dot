package org.formwright

import android.content.Context
import android.opengl.GLES30
import android.opengl.GLSurfaceView
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import java.nio.ByteBuffer
import java.nio.ByteOrder
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10

/** UI-thread camera/model state, with immutable frames delivered to the GL thread. */
class StudioSurface(context: Context, private val session: StudioSession) : GLSurfaceView(context) {
    private val renderer = StudioRenderer(
        context.assets.open("studio.vert").bufferedReader().use { it.readText() },
        context.assets.open("studio.frag").bufferedReader().use { it.readText() }
    )
    private val pinch = ScaleGestureDetector(context, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
        override fun onScale(detector: ScaleGestureDetector): Boolean {
            session.zoom(detector.scaleFactor)
            refresh()
            return true
        }
    })
    private var lastX = 0f
    private var lastY = 0f
    init {
        setEGLContextClientVersion(3)
        setEGLConfigChooser(8,8,8,8,24,0)
        setRenderer(renderer)
        renderMode = RENDERMODE_WHEN_DIRTY
        refresh()
    }
    fun refresh() {
        val packet = session.preview
        val camera = session.uniforms(width.coerceAtLeast(1), height.coerceAtLeast(1))!!
        queueEvent { renderer.update(packet,camera) }
        requestRender()
    }
    override fun onSizeChanged(w: Int,h: Int,oldw: Int,oldh: Int) {
        super.onSizeChanged(w,h,oldw,oldh)
        if (w > 0 && h > 0) refresh()
    }
    override fun onTouchEvent(event: MotionEvent): Boolean {
        pinch.onTouchEvent(event)
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> { lastX=event.x;lastY=event.y }
            MotionEvent.ACTION_MOVE -> {
                if (!pinch.isInProgress && event.pointerCount == 1) {
                    session.orbit((event.x-lastX)*.009f,(event.y-lastY)*.009f)
                    refresh()
                }
                lastX=event.x;lastY=event.y
            }
            MotionEvent.ACTION_POINTER_UP -> {
                val remaining=if(event.actionIndex==0) 1 else 0
                lastX=event.getX(remaining);lastY=event.getY(remaining)
            }
        }
        return true
    }
}

private class StudioRenderer(private val vertexSource: String, private val fragmentSource: String) : GLSurfaceView.Renderer {
    private var packet: PreviewPacket? = null
    private var uploaded: PreviewPacket? = null
    private var camera = floatArrayOf(0f,1f,0f,1f,3.4f,.9f,1f,2.4142137f,0f,0f,0f,0f)
    private var program = 0
    private var rotationLocation = -1
    private var viewLocation = -1
    private var centerLocation = -1
    private var vao = 0
    private val buffers = IntArray(2)
    private var width = 1
    private var height = 1

    fun update(packet: PreviewPacket, camera: FloatArray) {
        this.packet=packet
        this.camera=camera
    }
    private fun shader(type: Int, source: String): Int {
        val id=GLES30.glCreateShader(type)
        GLES30.glShaderSource(id,source);GLES30.glCompileShader(id)
        val status=IntArray(1);GLES30.glGetShaderiv(id,GLES30.GL_COMPILE_STATUS,status,0)
        check(status[0] == GLES30.GL_TRUE) { GLES30.glGetShaderInfoLog(id) }
        return id
    }
    override fun onSurfaceCreated(gl: GL10?, config: EGLConfig?) {
        uploaded=null
        val vertex=shader(GLES30.GL_VERTEX_SHADER,vertexSource)
        val fragment=shader(GLES30.GL_FRAGMENT_SHADER,fragmentSource)
        program=GLES30.glCreateProgram()
        GLES30.glAttachShader(program,vertex);GLES30.glAttachShader(program,fragment);GLES30.glLinkProgram(program)
        val status=IntArray(1);GLES30.glGetProgramiv(program,GLES30.GL_LINK_STATUS,status,0)
        check(status[0]==GLES30.GL_TRUE) { GLES30.glGetProgramInfoLog(program) }
        GLES30.glDeleteShader(vertex);GLES30.glDeleteShader(fragment)
        rotationLocation=GLES30.glGetUniformLocation(program,"rotation")
        viewLocation=GLES30.glGetUniformLocation(program,"view")
        centerLocation=GLES30.glGetUniformLocation(program,"center")
        val ids=IntArray(1);GLES30.glGenVertexArrays(1,ids,0);vao=ids[0]
        GLES30.glGenBuffers(2,buffers,0)
        GLES30.glEnable(GLES30.GL_DEPTH_TEST);GLES30.glEnable(GLES30.GL_CULL_FACE)
        GLES30.glFrontFace(GLES30.GL_CCW)
        GLES30.glClearColor(.143f,.168f,.209f,1f)
    }
    override fun onSurfaceChanged(gl: GL10?, width: Int, height: Int) {
        this.width=width.coerceAtLeast(1);this.height=height.coerceAtLeast(1)
        GLES30.glViewport(0,0,width,height)
    }
    private fun upload(packet: PreviewPacket) {
        val direct=ByteBuffer.allocateDirect(packet.data().remaining()).order(ByteOrder.nativeOrder())
        direct.put(packet.data());direct.flip()
        GLES30.glBindVertexArray(vao)
        GLES30.glBindBuffer(GLES30.GL_ARRAY_BUFFER,buffers[0])
        direct.position(PreviewPacket.HEADER)
        GLES30.glBufferData(GLES30.GL_ARRAY_BUFFER,packet.vertexCount*PreviewPacket.STRIDE,direct,GLES30.GL_STATIC_DRAW)
        for(i in 0..2) {
            GLES30.glVertexAttribPointer(i,if(i==2)4 else 3,if(i==2)GLES30.GL_UNSIGNED_SHORT else GLES30.GL_FLOAT,i==2,PreviewPacket.STRIDE,i*12)
            GLES30.glEnableVertexAttribArray(i)
        }
        GLES30.glBindBuffer(GLES30.GL_ELEMENT_ARRAY_BUFFER,buffers[1])
        direct.position(packet.indexOffset)
        GLES30.glBufferData(GLES30.GL_ELEMENT_ARRAY_BUFFER,packet.indexCount*4,direct,GLES30.GL_STATIC_DRAW)
        uploaded=packet
    }
    override fun onDrawFrame(gl: GL10?) {
        GLES30.glClear(GLES30.GL_COLOR_BUFFER_BIT or GLES30.GL_DEPTH_BUFFER_BIT)
        val model=packet ?: return
        if(uploaded !== model) upload(model)
        GLES30.glUseProgram(program)
        GLES30.glBindVertexArray(vao)
        camera[6]=width.toFloat()/height
        GLES30.glUniform4fv(rotationLocation,1,camera,0)
        GLES30.glUniform4fv(viewLocation,1,camera,4)
        GLES30.glUniform4fv(centerLocation,1,camera,8)
        GLES30.glDrawElements(GLES30.GL_TRIANGLES,model.indexCount,GLES30.GL_UNSIGNED_INT,0)
    }
}

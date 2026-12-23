// Software GLES3 host smoke; this is not an Android device test.
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <assert.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { W=384, H=384, HEADER=16, STRIDE=32 };
static unsigned char *read_file(const char *path, size_t *size) {
    FILE *f=fopen(path,"rb"); if(!f){perror(path);exit(1);}
    assert(fseek(f,0,SEEK_END)==0);long n=ftell(f);assert(n>0);
    rewind(f);unsigned char *buf=malloc((size_t)n+1);assert(buf);
    assert(fread(buf,1,(size_t)n,f)==(size_t)n);fclose(f);
    buf[n]=0;*size=(size_t)n;return buf;
}
static GLuint shader(GLenum kind,const char *path) {
    size_t n; unsigned char *source=read_file(path,&n);
    GLuint id=glCreateShader(kind);const char *str=(const char*)source;
    glShaderSource(id,1,&str,NULL);glCompileShader(id);free(source);
    GLint ok;glGetShaderiv(id,GL_COMPILE_STATUS,&ok);
    if(!ok){char log[4096];glGetShaderInfoLog(id,sizeof log,NULL,log);fprintf(stderr,"%s\n",log);exit(1);}
    return id;
}
static uint32_t u32(const unsigned char *p){
    return (uint32_t)p[0]|((uint32_t)p[1]<<8)|((uint32_t)p[2]<<16)|((uint32_t)p[3]<<24);
}
static void write_ppm(const char *path,const unsigned char *pixels){
    FILE *f=fopen(path,"wb");assert(f);
    fprintf(f,"P6\n%d %d\n255\n",W,H);
    for(int y=H-1;y>=0;y--)for(int x=0;x<W;x++)
        assert(fwrite(pixels+((size_t)y*W+x)*4,1,3,f)==3);
    assert(fclose(f)==0);
}
static void render_uniforms(GLuint prog,GLsizei count,const float values[12],unsigned char *pixels){
    glViewport(0,0,W,H);
    glClearColor(.143f,.168f,.209f,1.0f);glClear(GL_COLOR_BUFFER_BIT|GL_DEPTH_BUFFER_BIT);
    glUseProgram(prog);
    glUniform4fv(glGetUniformLocation(prog,"rotation"),1,values);
    glUniform4fv(glGetUniformLocation(prog,"view"),1,values+4);
    glUniform4fv(glGetUniformLocation(prog,"center"),1,values+8);
    glDrawElements(GL_TRIANGLES,count,GL_UNSIGNED_INT,0);
    glReadPixels(0,0,W,H,GL_RGBA,GL_UNSIGNED_BYTE,pixels);
    assert(glGetError()==GL_NO_ERROR);
}
static void render_projection(GLuint prog,GLsizei count,float yaw,float distance,float target_y,float target_x,float target_z,float ortho,unsigned char *pixels){
    const float values[12]={sinf(yaw),cosf(yaw),0,1,distance,target_y,(float)W/H,2.4142137f,target_x,target_z,ortho,0};
    render_uniforms(prog,count,values,pixels);
}
static void render(GLuint prog,GLsizei count,float yaw,float distance,float target_y,float target_x,float target_z,unsigned char *pixels){
    render_projection(prog,count,yaw,distance,target_y,target_x,target_z,0,pixels);
}
static size_t foreground(const unsigned char *p){
    size_t count=0;
    for(size_t i=0;i<(size_t)W*H;i++){
        const unsigned char *q=p+4*i;
        if(abs((int)q[0]-37)+abs((int)q[1]-43)+abs((int)q[2]-53)>12)count++;
    }
    return count;
}
static size_t changed(const unsigned char *a,const unsigned char *b){
    size_t count=0;
    for(size_t i=0;i<(size_t)W*H;i++)if(memcmp(a+i*4,b+i*4,4))count++;
    return count;
}
int main(int argc,char **argv){
    assert(argc==6 || argc==8 || (argc==9 && (!strcmp(argv[8],"--hand") || !strcmp(argv[8],"--legs") || !strcmp(argv[8],"--orthographic") || !strcmp(argv[8],"--angle") || !strcmp(argv[8],"--lighting")))); // packet, vertex source, fragment source, front ppm, orbit ppm
    size_t size;unsigned char *packet=read_file(argv[1],&size);
    assert(size>=HEADER && !memcmp(packet,"FWVIEW02",8));
    uint32_t vertices=u32(packet+8),indices=u32(packet+12);
    assert(vertices>0 && vertices<=1000000 && indices>0 && indices<=6000000 && indices%3==0);
    assert(size==HEADER+(size_t)vertices*STRIDE+(size_t)indices*4);
    EGLDisplay display=eglGetDisplay(EGL_DEFAULT_DISPLAY);assert(display!=EGL_NO_DISPLAY);
    assert(eglInitialize(display,NULL,NULL));assert(eglBindAPI(EGL_OPENGL_ES_API));
    const EGLint cfgattr[]={EGL_SURFACE_TYPE,EGL_PBUFFER_BIT,EGL_RENDERABLE_TYPE,EGL_OPENGL_ES3_BIT,
        EGL_RED_SIZE,8,EGL_GREEN_SIZE,8,EGL_BLUE_SIZE,8,EGL_ALPHA_SIZE,8,EGL_DEPTH_SIZE,24,EGL_NONE};
    EGLConfig config;EGLint n;assert(eglChooseConfig(display,cfgattr,&config,1,&n)&&n==1);
    const EGLint surfattr[]={EGL_WIDTH,W,EGL_HEIGHT,H,EGL_NONE};
    EGLSurface surface=eglCreatePbufferSurface(display,config,surfattr);assert(surface!=EGL_NO_SURFACE);
    const EGLint ctxattr[]={EGL_CONTEXT_CLIENT_VERSION,3,EGL_NONE};
    EGLContext context=eglCreateContext(display,config,EGL_NO_CONTEXT,ctxattr);assert(context!=EGL_NO_CONTEXT);
    assert(eglMakeCurrent(display,surface,surface,context));
    printf("GLES: %s | %s\n",glGetString(GL_VERSION),glGetString(GL_RENDERER));
    GLuint vs=shader(GL_VERTEX_SHADER,argv[2]),fs=shader(GL_FRAGMENT_SHADER,argv[3]);
    GLuint prog=glCreateProgram();glAttachShader(prog,vs);glAttachShader(prog,fs);glLinkProgram(prog);
    GLint linked;glGetProgramiv(prog,GL_LINK_STATUS,&linked);assert(linked);
    glDeleteShader(vs);glDeleteShader(fs);
    GLuint vao,vbo,ebo;glGenVertexArrays(1,&vao);glBindVertexArray(vao);
    glGenBuffers(1,&vbo);glBindBuffer(GL_ARRAY_BUFFER,vbo);
    glBufferData(GL_ARRAY_BUFFER,(GLsizeiptr)vertices*STRIDE,packet+HEADER,GL_STATIC_DRAW);
    for(GLuint i=0;i<3;i++){
        glVertexAttribPointer(i,i==2?4:3,i==2?GL_UNSIGNED_SHORT:GL_FLOAT,i==2?GL_TRUE:GL_FALSE,STRIDE,(const void*)(uintptr_t)(i*12));glEnableVertexAttribArray(i);
    }
    glGenBuffers(1,&ebo);glBindBuffer(GL_ELEMENT_ARRAY_BUFFER,ebo);
    glBufferData(GL_ELEMENT_ARRAY_BUFFER,(GLsizeiptr)indices*4,packet+HEADER+(size_t)vertices*STRIDE,GL_STATIC_DRAW);
    free(packet);glEnable(GL_DEPTH_TEST);glEnable(GL_CULL_FACE);glFrontFace(GL_CCW);
    unsigned char *front=malloc(W*H*4),*orbit=malloc(W*H*4),*again=malloc(W*H*4);
    assert(front&&orbit&&again);
    render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,front);
    render(prog,(GLsizei)indices,.8f,2.8f,.9f,0,0,orbit);
    render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,again);
    size_t a=foreground(front),b=foreground(orbit),delta=changed(front,orbit);
    printf("front foreground=%zu orbit foreground=%zu changed=%zu repeat=%zu\n",a,b,delta,changed(front,again));
    if (a<=1000 || b<=1000 || delta<=1000 || changed(front,again)!=0) {
        fprintf(stderr,"Pixel regression: empty, unchanged orbit, or unstable redraw\n");
        free(front);free(orbit);free(again);
        return 1;
    }
    write_ppm(argv[4],front);write_ppm(argv[5],orbit);
    if(argc==8){
        float distance,target;FILE *f=fopen(argv[6],"r");assert(f);
        assert(fscanf(f,"%f %f",&distance,&target)==2);fclose(f);
        assert(isfinite(distance)&&distance>=.18f&&distance<=8.f&&isfinite(target)&&target>=-.2f&&target<=2.2f);
        render(prog,(GLsizei)indices,0,distance,target,0,0,again);
        assert(foreground(again)>a && changed(front,again)>1000);
        write_ppm(argv[7],again);
        render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,again);
        assert(changed(front,again)==0);
        puts("Face framing: changed foreground with same vertex buffers; exact body reset");
    }
    if(argc==9){
        size_t length;unsigned char *camera=read_file(argv[6],&length);
        assert(length==48);
        float values[12];
        for(size_t i=0;i<12;i++){uint32_t bits=u32(camera+4*i); memcpy(&values[i],&bits,4);assert(isfinite(values[i]));}
        free(camera);
        assert(values[2]==0 && values[3]==1);
        if(!strcmp(argv[8],"--lighting")){
            assert(values[0]==0 && values[1]==1 && values[4]==3.4f && values[10]==0 && (values[11]==1 || values[11]==2));
            render_uniforms(prog,(GLsizei)indices,values,again);
            assert(foreground(again)>1000 && changed(front,again)>1000);
            write_ppm(argv[7],again);
            render_uniforms(prog,(GLsizei)indices,values,orbit);
            assert(changed(orbit,again)==0);
            render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,again);
            assert(changed(front,again)==0);
            puts("Studio lighting: visible change, exact repeat and exact default restoration");
        } else if(!strcmp(argv[8],"--angle")){
            assert(values[4]==.95f && values[5]>1.6f && values[6]==1 && values[10]==1 && values[11]==0);
            assert(fabsf(fabsf(values[0])+fabsf(values[1])-1)<.000001f);
            render_uniforms(prog,(GLsizei)indices,values,orbit);
            render_uniforms(prog,(GLsizei)indices,values,again);
            assert(foreground(again)>1000 && changed(orbit,again)==0);
            write_ppm(argv[7],again);
            printf("Exact profile: foreground=%zu; exact repeat using native camera packet\n",foreground(again));
        } else if(!strcmp(argv[8],"--legs")){
            assert(values[0]==0 && values[1]==1 && values[4]==1.9f && values[10]==0 && values[11]==0);
            render_uniforms(prog,(GLsizei)indices,values,again);
            assert(foreground(again)>1000 && changed(front,again)>1000);
            write_ppm(argv[7],again);
            render_uniforms(prog,(GLsizei)indices,values,orbit);
            assert(changed(orbit,again)==0);
            render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,again);
            assert(changed(front,again)==0);
            puts("Lower-body framing: exact repeated focus and full-body reset using same vertex buffers");
        } else if(!strcmp(argv[8],"--orthographic")){
            assert(values[0]==0 && values[1]==1);
            assert((values[4]==3.4f || values[4]==.60f) && values[10]==1 && values[11]==0);
            render(prog,(GLsizei)indices,0,values[4],values[5],values[8],values[9],orbit);
            render_projection(prog,(GLsizei)indices,0,values[4],values[5],values[8],values[9],1,again);
            const size_t delta=changed(orbit,again);
            printf("Orthographic projection: foreground=%zu changed=%zu\n",foreground(again),delta);
            assert(foreground(again)>1000 && delta>100);
            write_ppm(argv[7],again);
            render(prog,(GLsizei)indices,0,values[4],values[5],values[8],values[9],again);
            assert(changed(orbit,again)==0);
            puts("Orthographic projection: exact perspective reset using same vertex buffers");
        } else {
        assert(values[0]==0 && values[1]==1);
        assert(values[4]==.60f && fabsf(values[8])>.1f && values[10]==0 && values[11]==0);
        render(prog,(GLsizei)indices,0,values[4],values[5],values[8],values[9],again);
        size_t skin=0;
        for(int y=H/2-48;y<H/2+48;y++)for(int x=W/2-48;x<W/2+48;x++){
            const unsigned char *q=again+((size_t)y*W+x)*4;
            if(q[0]>100 && q[0]>q[1] && q[1]>q[2]) skin++;
        }
        printf("Hand framing: center skin=%zu; changed=%zu\n",skin,changed(front,again));
        assert(skin>500 && changed(front,again)>1000);
        write_ppm(argv[7],again);
        if(fabsf(values[9])>.05f){
            render(prog,(GLsizei)indices,0,values[4],values[5],values[8],0,orbit);
            assert(changed(orbit,again)>1000);
        }
        render(prog,(GLsizei)indices,0,3.4f,.9f,0,0,again);
        assert(changed(front,again)==0);
        puts("Hand framing: exact body reset using same vertex buffers");
        }
    }
    free(front);free(orbit);free(again);
    glDeleteBuffers(1,&ebo);glDeleteBuffers(1,&vbo);glDeleteVertexArrays(1,&vao);glDeleteProgram(prog);
    assert(eglMakeCurrent(display,EGL_NO_SURFACE,EGL_NO_SURFACE,EGL_NO_CONTEXT));
    assert(eglDestroyContext(display,context));assert(eglDestroySurface(display,surface));assert(eglTerminate(display));
    return 0;
}

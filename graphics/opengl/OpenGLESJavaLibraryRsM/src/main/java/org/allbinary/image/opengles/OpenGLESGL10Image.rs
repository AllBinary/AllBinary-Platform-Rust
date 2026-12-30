//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
// 
// By agreeing to this license you and any business entity you represent are
// legally bound to the AllBinary Open License Version 1 legal agreement.
// 
// You may obtain the AllBinary Open License Version 1 legal agreement from
// AllBinary or the root directory of AllBinary's AllBinary Platform repository.
// 
// Created By: Travis Berthelot
//  
// Generated Code Do Not Modify
// package org.allbinary.image.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::nio::ByteBuffer::ByteBuffer;
use crate::java::nio::ByteOrder::ByteOrder;
use crate::java::nio::FloatBuffer::FloatBuffer;
use crate::javax::microedition::khronos::opengles::GL::GL;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::graphics::displayable::DisplayInfoSingleton::DisplayInfoSingleton;
use crate::org::allbinary::graphics::opengles::OpenGLLogUtil::OpenGLLogUtil;
use crate::org::allbinary::opengles::GLUtil::GLUtil;
use crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactory;
use crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactory;
use super::OpenGLESImage::OpenGLESImage;
use super::OpenGLESImageDraw::OpenGLESImageDraw;
use super::OpenGLESImageProperties::OpenGLESImageProperties;
use super::OpenGLESImageProcessor::OpenGLESImageProcessor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct OpenGLESGL10Image {
    pub base: OpenGLESImage,
    pub textureVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub realOpenGLESImageDraw: Option<Rc<RefCell<OpenGLESImageDraw>>>,
    pub openGLESImageDraw: Option<Rc<RefCell<OpenGLESImageDraw>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESGL10Image
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESGL10Image {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.realOpenGLESImageDraw, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageDraw, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.realOpenGLESImageDraw);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageDraw);
    }
}


impl OpenGLESGL10Image {
    

    pub fn new_struct(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Self {
        let mut this = Self {
            base: OpenGLESImage::new_struct(image.clone(), bitmapFactory.clone(), textureFactory.clone()),
            textureVertexFloatBuffer: None,
            realOpenGLESImageDraw: None,
            openGLESImageDraw: None,
        };
        this.textureVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 2)).asFloatBuffer();
        this.openGLESImageDraw = OpenGLESImageDraw::getInstance();
        // super(...) is in the struct literal above
        this.initVertices();
        this
    }

    pub fn new(mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>, mut bitmapFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::graphics::PlatformBitmapBaseFactory::PlatformBitmapBaseFactoryDyn>>>, mut textureFactory: Option<Rc<RefCell<dyn crate::org::allbinary::platform::opengles::PlatformTextureBaseFactory::PlatformTextureBaseFactoryDyn>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(image.clone(), bitmapFactory.clone(), textureFactory.clone()))));
        jcall!(this).realOpenGLESImageDraw = OpenGLESGL10ImageAnonymous1::new(Option::as_ref(&this).expect("outer object").as_ptr(), this.clone()).map(|reference| Rc::new(RefCell::new(Rc::try_unwrap(reference).ok().expect("new object is not shared").into_inner().base)));
        this
    }
    

    pub fn initVertices(&mut self) {
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(1.0_f32);
        jcall!(self.textureVertexFloatBuffer).put(0.0_f32);
        jcall!(self.textureVertexFloatBuffer).rewind();
    }
    

    pub fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) {
        let mut gl10: Option<Rc<RefCell<dyn GL10>>> = (|| -> Option<Rc<RefCell<dyn GL10>>> { panic!("ClassCastException: a Rust dyn GL cannot be cast to dyn GL10") })();
        if { let java_arguments = (gl10.clone(),); self.base.initTexture(java_arguments.0) } {
            jcall!(self.textureFactory).load(gl10.clone(), crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), 0, None /* Java this: a &mut self method has no Rc of itself */, 0, true);
            jcall!(gl10).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            self.openGLESImageDraw = self.realOpenGLESImageDraw.clone();
            jcall!(OpenGLLogUtil::getInstance()).logError2(gl10.clone(), None /* Java this: a &mut self method has no Rc of itself */);
        }
    }
    

    pub fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) {
        jcall!(self.openGLESImageDraw).drawRegion(gl.clone(), viewHeight.clone(), x_src.clone(), y_src.clone(), width.clone(), height.clone(), x.clone(), y.clone(), z.clone());
    }
    

    pub fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) {
        jcall!(self.openGLESImageDraw).draw(gl.clone(), x.clone(), y.clone(), z.clone());
    }
}
impl std::ops::Deref for OpenGLESGL10Image {
    type Target = OpenGLESImage;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLESGL10Image {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn for OpenGLESGL10Image {
    fn as_OpenGLESImage(&self) -> &crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage { &self.base }
    fn as_OpenGLESImage_mut(&mut self) -> &mut crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage { &mut self.base }
    fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) { Self::drawRegion(self, gl, viewHeight, x_src, y_src, width, height, x, y, z) }
    fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) { Self::draw(self, gl, x, y, z) }
}
impl crate::javax::microedition::lcdui::Image::ImageDyn for OpenGLESGL10Image {
    fn as_Image(&self) -> &crate::javax::microedition::lcdui::Image::Image { &self.base.base }
    fn as_Image_mut(&mut self) -> &mut crate::javax::microedition::lcdui::Image::Image { &mut self.base.base }
    fn getType(&mut self) -> i32 { crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImage::getType(crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn::as_OpenGLESImage_mut(self)) }
}
impl crate::org::allbinary::image::opengles::OpenGLSurfaceChangedInterface::OpenGLSurfaceChangedInterface for OpenGLESGL10Image {
    fn set(&mut self, mut gl: Option<Rc<RefCell<dyn GL>>>) { Self::set(self, gl) }
}


pub struct OpenGLESGL10ImageAnonymous1 {
    pub base: OpenGLESImageDraw,
    pub glUtil: Option<Rc<RefCell<GLUtil>>>,
    pub displayInfoSingleton: Option<Rc<RefCell<DisplayInfoSingleton>>>,
    pub textureVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub regionTextureRectangleFloatArray: Vec<f32>,
    pub regionTextureVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub regionRectangleFloatArray: Vec<f32>,
    pub regionRectangleVertexFloatBuffer: Option<Rc<RefCell<FloatBuffer>>>,
    pub openGLESImageProperties: Option<Rc<RefCell<OpenGLESImageProperties>>>,
    pub jouter: *mut OpenGLESGL10Image,
    pub jouter_rc: Option<Rc<RefCell<OpenGLESGL10Image>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of OpenGLESGL10ImageAnonymous1
impl crate::java::lang::JavaCycles::JavaTrace for OpenGLESGL10ImageAnonymous1 {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.glUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.displayInfoSingleton, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.textureVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.regionTextureVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.regionRectangleVertexFloatBuffer, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.openGLESImageProperties, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.jouter_rc, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.glUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.displayInfoSingleton);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.textureVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.regionTextureVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.regionRectangleVertexFloatBuffer);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.openGLESImageProperties);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.jouter_rc);
    }
}


impl OpenGLESGL10ImageAnonymous1 {

    pub fn new_struct(jouter: *mut OpenGLESGL10Image, jouter_rc: Option<Rc<RefCell<OpenGLESGL10Image>>>) -> Self {
        let mut this = Self {
            base: OpenGLESImageDraw::new_struct(),
            jouter: jouter,
            jouter_rc: jouter_rc.clone(),
            glUtil: None,
            displayInfoSingleton: None,
            textureVertexFloatBuffer: None,
            regionTextureRectangleFloatArray: Vec::new(),
            regionTextureVertexFloatBuffer: None,
            regionRectangleFloatArray: Vec::new(),
            regionRectangleVertexFloatBuffer: None,
            openGLESImageProperties: None,
        };
        this.glUtil = GLUtil::getInstance();
        this.displayInfoSingleton = DisplayInfoSingleton::getInstance();
        this.textureVertexFloatBuffer = (unsafe { &mut *jouter }).textureVertexFloatBuffer.clone();
        this.regionTextureRectangleFloatArray = vec![0.0_f32; (8) as usize];
        this.regionTextureVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 2)).asFloatBuffer();
        this.regionRectangleFloatArray = vec![0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32];
        this.regionRectangleVertexFloatBuffer = jcall!(ByteBuffer::allocateDirect(4 * 4 * 3)).asFloatBuffer();
        this.openGLESImageProperties = (unsafe { &mut *jouter }).openGLESImageProperties.clone();
        this
    }

    pub fn new(jouter: *mut OpenGLESGL10Image, jouter_rc: Option<Rc<RefCell<OpenGLESGL10Image>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(jouter, jouter_rc.clone()))))
    }
        

        pub fn drawRegion(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut viewHeight: i32, mut x_src: f32, mut y_src: f32, mut width: f32, mut height: f32, mut x: i32, mut y: i32, mut z: i32) {
            let mut imageWidth: i32 = (unsafe { &mut *self.jouter }).getWidth();
            let mut imageHeight: i32 = (unsafe { &mut *self.jouter }).getHeight();
            self.regionRectangleFloatArray[(7) as usize] = ((viewHeight) as f32);
            self.regionRectangleFloatArray[(1) as usize] = self.regionRectangleFloatArray[(7) as usize] - height;
            self.regionRectangleFloatArray[(3) as usize] = width.clone();
            self.regionRectangleFloatArray[(4) as usize] = { let java_value = (self.regionRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
            self.regionRectangleFloatArray[(9) as usize] = { let java_value = (self.regionRectangleFloatArray[(3) as usize]).clone(); java_value }.clone();
            self.regionRectangleFloatArray[(10) as usize] = { let java_value = (self.regionRectangleFloatArray[(7) as usize]).clone(); java_value }.clone();
            self.regionTextureRectangleFloatArray[(0) as usize] = x_src / ((imageWidth) as f32);
            self.regionTextureRectangleFloatArray[(1) as usize] = (y_src + height) / ((imageHeight) as f32);
            self.regionTextureRectangleFloatArray[(2) as usize] = (x_src + width) / ((imageWidth) as f32);
            self.regionTextureRectangleFloatArray[(3) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
            self.regionTextureRectangleFloatArray[(4) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(0) as usize]).clone(); java_value }.clone();
            self.regionTextureRectangleFloatArray[(5) as usize] = y_src / ((imageHeight) as f32);
            self.regionTextureRectangleFloatArray[(6) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(2) as usize]).clone(); java_value }.clone();
            self.regionTextureRectangleFloatArray[(7) as usize] = { let java_value = (self.regionTextureRectangleFloatArray[(5) as usize]).clone(); java_value }.clone();
            let mut u_center: f32 = (self.regionTextureRectangleFloatArray[(0) as usize] + self.regionTextureRectangleFloatArray[(2) as usize]) / 2.0_f32;
            let mut v_center: f32 = (self.regionTextureRectangleFloatArray[(5) as usize] + self.regionTextureRectangleFloatArray[(1) as usize]) / 2.0_f32;
            jcall!(self.glUtil).rotateUVs(self.regionTextureRectangleFloatArray.clone(), ((-({ let java_field = jcall!(self.openGLESImageProperties).angle.clone(); java_field })) as f32), u_center.clone(), v_center.clone());
            jcall!(gl).glPushMatrix();
            let mut imageProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessorDyn>>> = (unsafe { &mut *self.jouter }).imageProcessor.clone();
            jcall!((unsafe { &mut *self.jouter }).openGLESImageTranslate).translate(gl.clone(), self.jouter_rc.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>), ((x) as f32), ((-y) as f32));
            jcall!(imageProcessor).scale(gl.clone(), ({ let java_field = jcall!(self.openGLESImageProperties).scaleX.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).scaleY.clone(); java_field }).clone());
            jcall!(imageProcessor).colorMask(gl.clone(), ({ let java_field = jcall!(self.openGLESImageProperties).redf.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).greenf.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).bluef.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).alphaf.clone(); java_field }).clone());
            jcall!((unsafe { &mut *self.jouter }).openGLESImageTranslate).translate2(gl.clone(), self.jouter_rc.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>));
            jcall!(self.regionRectangleVertexFloatBuffer).put(self.regionRectangleFloatArray.clone());
            jcall!(self.glUtil).position(self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
            jcall!(gl).glVertexPointer(3, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
            jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glEnable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            jcall!(gl).glBindTexture(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).textureID.clone(); java_field }).clone());
            jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
            jcall!(self.regionTextureVertexFloatBuffer).put(self.regionTextureRectangleFloatArray.clone());
            jcall!(self.glUtil).position(self.regionTextureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
            jcall!(gl).glTexCoordPointer(2, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionTextureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
            jcall!(gl).glDrawArrays(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TRIANGLE_STRIP.with(Clone::clone).clone(), 0, 4);
            jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            jcall!(gl).glPopMatrix();
        }
        

        pub fn draw(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut x: i32, mut y: i32, mut z: i32) {
            let mut width: i32 = (unsafe { &mut *self.jouter }).getWidth();
            let mut height: i32 = (unsafe { &mut *self.jouter }).getHeight();
            self.regionRectangleFloatArray[(7) as usize] = ((jcall!(self.displayInfoSingleton).getLastHeight()) as f32);
            self.regionRectangleFloatArray[(1) as usize] = self.regionRectangleFloatArray[(7) as usize] - ((height) as f32);
            self.regionRectangleFloatArray[(3) as usize] = ((width) as f32);
            self.regionRectangleFloatArray[(4) as usize] = { let java_value = (self.regionRectangleFloatArray[(1) as usize]).clone(); java_value }.clone();
            self.regionRectangleFloatArray[(9) as usize] = { let java_value = (self.regionRectangleFloatArray[(3) as usize]).clone(); java_value }.clone();
            self.regionRectangleFloatArray[(10) as usize] = { let java_value = (self.regionRectangleFloatArray[(7) as usize]).clone(); java_value }.clone();
            self.regionTextureRectangleFloatArray[(0) as usize] = 0.0_f32;
            self.regionTextureRectangleFloatArray[(1) as usize] = 1.0_f32;
            self.regionTextureRectangleFloatArray[(2) as usize] = 1.0_f32;
            self.regionTextureRectangleFloatArray[(3) as usize] = 1.0_f32;
            self.regionTextureRectangleFloatArray[(4) as usize] = 0.0_f32;
            self.regionTextureRectangleFloatArray[(5) as usize] = 0.0_f32;
            self.regionTextureRectangleFloatArray[(6) as usize] = 1.0_f32;
            self.regionTextureRectangleFloatArray[(7) as usize] = 0.0_f32;
            jcall!(gl).glPushMatrix();
            jcall!((unsafe { &mut *self.jouter }).openGLESImageTranslate).translate(gl.clone(), self.jouter_rc.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>), ((x) as f32), ((-y) as f32));
            let mut imageProcessor: Option<Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImageProcessor::OpenGLESImageProcessorDyn>>> = (unsafe { &mut *self.jouter }).imageProcessor.clone();
            jcall!(imageProcessor).scale(gl.clone(), ({ let java_field = jcall!(self.openGLESImageProperties).scaleX.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).scaleY.clone(); java_field }).clone());
            jcall!(imageProcessor).colorMask(gl.clone(), ({ let java_field = jcall!(self.openGLESImageProperties).redf.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).greenf.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).bluef.clone(); java_field }).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).alphaf.clone(); java_field }).clone());
            jcall!((unsafe { &mut *self.jouter }).openGLESImageTranslate).translate2(gl.clone(), self.jouter_rc.clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::image::opengles::OpenGLESImage::OpenGLESImageDyn>>));
            jcall!(self.regionRectangleVertexFloatBuffer).put(self.regionRectangleFloatArray.clone());
            jcall!(self.glUtil).position(self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
            jcall!(gl).glVertexPointer(3, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.regionRectangleVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
            jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glEnable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            jcall!(gl).glBindTexture(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone(), ({ let java_field = jcall!(self.openGLESImageProperties).textureID.clone(); java_field }).clone());
            jcall!(gl).glEnableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
            jcall!(self.glUtil).rotateUVs(self.regionTextureRectangleFloatArray.clone(), ((-({ let java_field = jcall!(self.openGLESImageProperties).angle.clone(); java_field })) as f32), 0.5_f32, 0.5_f32);
            jcall!(self.glUtil).position(self.textureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
            jcall!(self.textureVertexFloatBuffer).put(self.regionTextureRectangleFloatArray.clone());
            jcall!(self.glUtil).position(self.textureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
            jcall!(gl).glTexCoordPointer(2, crate::javax::microedition::khronos::opengles::GL10::GL10_GL_FLOAT.with(Clone::clone).clone(), 0, self.textureVertexFloatBuffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>));
            jcall!(gl).glDrawArrays(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TRIANGLE_STRIP.with(Clone::clone).clone(), 0, 4);
            jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_VERTEX_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glDisableClientState(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_COORD_ARRAY.with(Clone::clone).clone());
            jcall!(gl).glDisable(crate::javax::microedition::khronos::opengles::GL10::GL10_GL_TEXTURE_2D.with(Clone::clone).clone());
            jcall!(gl).glPopMatrix();
        }
}
impl std::ops::Deref for OpenGLESGL10ImageAnonymous1 {
    type Target = OpenGLESImageDraw;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for OpenGLESGL10ImageAnonymous1 {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}




// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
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
// package org.allbinary.graphics.opengles.shader
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::khronos::egl::EGLConfig::EGLConfig;
use crate::javax::microedition::khronos::opengles::GL10::GL10;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use super::ShaderUpdater::ShaderUpdater;
use super::ShaderStrings::ShaderStrings;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct CompositeShaderUpdater {
    pub base: ShaderUpdater,
    pub commonSeps: Option<Rc<RefCell<CommonSeps>>>,
    pub shaderStrings: Option<Rc<RefCell<ShaderStrings>>>,
    pub uniformBlockHandleArray: Vec<i32>,
    pub uniformBlockArray: Vec<String>,
    pub uniformHandleArray: Vec<i32>,
    pub uniformArray: Vec<String>,
    pub attributeHandleArray: Vec<i32>,
    pub attributeArray: Vec<String>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of CompositeShaderUpdater
impl crate::java::lang::JavaCycles::JavaTrace for CompositeShaderUpdater {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonSeps, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.shaderStrings, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonSeps);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.shaderStrings);
    }
}

pub static CompositeShaderUpdater_instanceC: crate::JavaStatic<Option<Rc<RefCell<dyn CompositeShaderUpdaterDyn>>>> = crate::JavaStatic::new(|| CompositeShaderUpdater::new(jcall!(StringUtil::getInstance()).getArrayInstance(), jcall!(StringUtil::getInstance()).getArrayInstance(), jcall!(StringUtil::getInstance()).getArrayInstance(), ({ let java_field = jcall!(NullUtil::getInstance()).NULL_INT_ARRAY.clone(); java_field }).clone()).map(|reference| reference as Rc<RefCell<dyn CompositeShaderUpdaterDyn>>));

impl CompositeShaderUpdater {
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn CompositeShaderUpdaterDyn>>> {
        return CompositeShaderUpdater_instanceC.with(Clone::clone).clone();
    }
    

    pub fn new_struct(mut uniformBlockArray: Vec<String>, mut uniformArray: Vec<String>, mut attributeArray: Vec<String>, mut attributeHandleArray: Vec<i32>) -> Self {
        let mut this = Self {
            base: ShaderUpdater::new_struct(),
            commonSeps: None,
            shaderStrings: None,
            uniformBlockHandleArray: Vec::new(),
            uniformBlockArray: Vec::new(),
            uniformHandleArray: Vec::new(),
            uniformArray: Vec::new(),
            attributeHandleArray: Vec::new(),
            attributeArray: Vec::new(),
        };
        this.commonSeps = CommonSeps::getInstance();
        this.shaderStrings = ShaderStrings::getInstance();
        this.uniformBlockArray = uniformBlockArray.clone();
        this.uniformBlockHandleArray = { let java_value = (vec![0; ((this.uniformBlockArray.len() as i32)) as usize]).clone(); java_value };
        this.uniformArray = uniformArray.clone();
        this.uniformHandleArray = { let java_value = (vec![0; ((this.uniformArray.len() as i32)) as usize]).clone(); java_value };
        this.attributeArray = attributeArray.clone();
        this.attributeHandleArray = attributeHandleArray.clone();
        this
    }

    pub fn new(mut uniformBlockArray: Vec<String>, mut uniformArray: Vec<String>, mut attributeArray: Vec<String>, mut attributeHandleArray: Vec<i32>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(uniformBlockArray, uniformArray, attributeArray, attributeHandleArray))))
    }
    

    pub fn onSurfaceCreated(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut eglConfig: Option<Rc<RefCell<EGLConfig>>>, mut programHandle: i32) {
    }
    

    pub fn onSurfaceDestroyed(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) {
    }
}
impl std::ops::Deref for CompositeShaderUpdater {
    type Target = ShaderUpdater;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for CompositeShaderUpdater {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

pub trait CompositeShaderUpdaterDyn: crate::org::allbinary::graphics::opengles::shader::ShaderUpdater::ShaderUpdaterDyn {
    fn as_CompositeShaderUpdater(&self) -> &CompositeShaderUpdater;
    fn as_CompositeShaderUpdater_mut(&mut self) -> &mut CompositeShaderUpdater;
    fn onSurfaceCreated(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>, mut eglConfig: Option<Rc<RefCell<EGLConfig>>>, mut programHandle: i32) { CompositeShaderUpdater::onSurfaceCreated(self.as_CompositeShaderUpdater_mut(), gl, eglConfig, programHandle) }
    fn onSurfaceDestroyed(&mut self, mut gl: Option<Rc<RefCell<dyn GL10>>>) { CompositeShaderUpdater::onSurfaceDestroyed(self.as_CompositeShaderUpdater_mut(), gl) }
}
impl CompositeShaderUpdaterDyn for CompositeShaderUpdater {
    fn as_CompositeShaderUpdater(&self) -> &CompositeShaderUpdater { self }
    fn as_CompositeShaderUpdater_mut(&mut self) -> &mut CompositeShaderUpdater { self }
}

impl crate::org::allbinary::graphics::opengles::shader::ShaderUpdater::ShaderUpdaterDyn for CompositeShaderUpdater {
    fn as_ShaderUpdater(&self) -> &crate::org::allbinary::graphics::opengles::shader::ShaderUpdater::ShaderUpdater { &self.base }
    fn as_ShaderUpdater_mut(&mut self) -> &mut crate::org::allbinary::graphics::opengles::shader::ShaderUpdater::ShaderUpdater { &mut self.base }
}



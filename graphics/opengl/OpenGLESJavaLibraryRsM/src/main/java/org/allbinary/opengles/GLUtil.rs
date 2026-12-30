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
// package org.allbinary.opengles
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::java::nio::Buffer::Buffer;
use crate::java::nio::ByteBuffer::ByteBuffer;
use crate::java::nio::ByteOrder::ByteOrder;
use crate::java::nio::FloatBuffer::FloatBuffer;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct GLUtil {
    pub BYTES_PER_FLOAT: i32,
    pub NULL_FLOAT_BUFFER: Option<Rc<RefCell<FloatBuffer>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of GLUtil
impl crate::java::lang::JavaCycles::JavaTrace for GLUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.NULL_FLOAT_BUFFER, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.NULL_FLOAT_BUFFER);
    }
}

pub static GLUtil_instance: crate::JavaStatic<Option<Rc<RefCell<GLUtil>>>> = crate::JavaStatic::new(|| GLUtil::new());

impl GLUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            BYTES_PER_FLOAT: 0,
            NULL_FLOAT_BUFFER: None,
        };
        this.BYTES_PER_FLOAT = 4;
        this.NULL_FLOAT_BUFFER = jcall!(ByteBuffer::allocateDirect(0)).asFloatBuffer();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<GLUtil>>> {
        return GLUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn makeFloatBuffer3(&mut self, mut p_a: f32, mut p_b: f32, mut p_c: f32) -> Option<Rc<RefCell<FloatBuffer>>> {
        let mut b: Option<Rc<RefCell<ByteBuffer>>> = ByteBuffer::allocateDirect(3 * self.BYTES_PER_FLOAT);
        jcall!(b).order(ByteOrder::nativeOrder());
        let mut buffer: Option<Rc<RefCell<FloatBuffer>>> = jcall!(b).asFloatBuffer();
        jcall!(buffer).put(p_a.clone());
        jcall!(buffer).put(p_b.clone());
        jcall!(buffer).put(p_c.clone());
        self.position(buffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        return buffer.clone();
    }
    

    pub fn makeFloatBuffer4(&mut self, mut p_a: f32, mut p_b: f32, mut p_c: f32, mut p_d: f32) -> Option<Rc<RefCell<FloatBuffer>>> {
        let mut b: Option<Rc<RefCell<ByteBuffer>>> = ByteBuffer::allocateDirect(4 * self.BYTES_PER_FLOAT);
        jcall!(b).order(ByteOrder::nativeOrder());
        let mut buffer: Option<Rc<RefCell<FloatBuffer>>> = jcall!(b).asFloatBuffer();
        jcall!(buffer).put(p_a.clone());
        jcall!(buffer).put(p_b.clone());
        jcall!(buffer).put(p_c.clone());
        jcall!(buffer).put(p_d.clone());
        self.position(buffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        return buffer.clone();
    }
    

    pub fn makeFloatBuffer(&mut self, mut byteBuffer: Option<Rc<RefCell<ByteBuffer>>>) -> Option<Rc<RefCell<FloatBuffer>>> {
        let mut b: Option<Rc<RefCell<ByteBuffer>>> = ByteBuffer::allocateDirect(jcall!(byteBuffer).limit() * self.BYTES_PER_FLOAT);
        jcall!(b).order(ByteOrder::nativeOrder());
        let mut buffer: Option<Rc<RefCell<FloatBuffer>>> = jcall!(b).asFloatBuffer();
        let mut unsigned: i32 = 0;
        let mut v: f32 = 0.0_f32;
        while jcall!(byteBuffer).hasRemaining() {
            unsigned = { let java_value = ((((jcall!(byteBuffer).get()) as i32)) & 0xFF).clone(); java_value };
            v = (((unsigned) as f32)) / 255.0_f32;
            jcall!(buffer).put(v.clone());
        }
        self.position(buffer.clone().map(|reference| reference as Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>), 0);
        return buffer.clone();
    }
    

    pub fn position(&mut self, mut buffer: Option<Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>>, mut newPosition: i32) -> Option<Rc<RefCell<dyn crate::java::nio::Buffer::BufferDyn>>> {
        return { let java_chain = (buffer).clone(); jcall!(java_chain).as_Buffer_mut().position1(newPosition.clone()); java_chain };
    }
    

    pub fn rotateUVs(&mut self, mut uvs: Vec<f32>, mut angleDegrees: f32, mut pivotU: f32, mut pivotV: f32) {
        let mut angleRad: f64 = ((((angleDegrees) as f64)) as f64).to_radians();
        let mut cosA: f64 = ((angleRad.clone()) as f64).cos();
        let mut sinA: f64 = ((angleRad.clone()) as f64).sin();
        for i in (0..(uvs.len() as i32)).step_by((2) as usize) {
            let mut u: f32 = uvs[(i) as usize].clone();
            let mut v: f32 = uvs[(i + 1) as usize].clone();
            let mut du: f32 = u - pivotU;
            let mut dv: f32 = v - pivotV;
            let mut ru: f32 = (((((du) as f64) * cosA - ((dv) as f64) * sinA)) as f32) + pivotU;
            let mut rv: f32 = (((((du) as f64) * sinA + ((dv) as f64) * cosA)) as f32) + pivotV;
            uvs[(i) as usize] = ru.clone();
            uvs[(i + 1) as usize] = rv.clone();
        }
    }
}


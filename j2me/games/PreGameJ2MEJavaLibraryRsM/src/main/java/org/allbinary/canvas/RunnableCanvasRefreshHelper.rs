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
// package org.allbinary.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvas;
use super::Processor::Processor;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct RunnableCanvasRefreshHelper {
    pub base: Processor,
    pub runnableCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of RunnableCanvasRefreshHelper
impl crate::java::lang::JavaCycles::JavaTrace for RunnableCanvasRefreshHelper {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.runnableCanvas, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.runnableCanvas);
    }
}


impl RunnableCanvasRefreshHelper {
    

    pub fn new_struct(mut runnableCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>) -> Self {
        let mut this = Self {
            base: Processor::new_struct(),
            runnableCanvas: None,
        };
        this.runnableCanvas = runnableCanvas.clone();
        this
    }

    pub fn new(mut runnableCanvas: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::displayable::MyCanvas::MyCanvasDyn>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(runnableCanvas))))
    }
    

    pub fn process(&mut self) {
        jcall!(self.runnableCanvas).repaint();
    }
}
impl std::ops::Deref for RunnableCanvasRefreshHelper {
    type Target = Processor;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for RunnableCanvasRefreshHelper {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::canvas::Processor::ProcessorDyn for RunnableCanvasRefreshHelper {
    fn as_Processor(&self) -> &crate::org::allbinary::canvas::Processor::Processor { &self.base }
    fn as_Processor_mut(&mut self) -> &mut crate::org::allbinary::canvas::Processor::Processor { &mut self.base }
    fn process(&mut self) { Self::process(self) }
}



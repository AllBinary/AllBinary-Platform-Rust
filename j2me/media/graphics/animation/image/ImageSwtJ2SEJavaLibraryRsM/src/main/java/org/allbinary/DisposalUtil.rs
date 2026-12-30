// 
// AllBinary Open License Version 1 
// Copyright (c) 2022 AllBinary 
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
// package org.allbinary
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Image::Image;
use crate::org::allbinary::string::CommonStrings::CommonStrings;
use crate::org::eclipse::swt::graphics::Resource::Resource;
use crate::org::microemu::device::swt::SwtMutableImage::SwtMutableImage;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct DisposalUtil {
    pub commonStrings: Option<Rc<RefCell<CommonStrings>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of DisposalUtil
impl crate::java::lang::JavaCycles::JavaTrace for DisposalUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.commonStrings, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.commonStrings);
    }
}

pub static DisposalUtil_instance: crate::JavaStatic<Option<Rc<RefCell<DisposalUtil>>>> = crate::JavaStatic::new(|| DisposalUtil::new());

impl DisposalUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            commonStrings: None,
        };
        this.commonStrings = CommonStrings::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<DisposalUtil>>> {
        return DisposalUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn disposeImage(&mut self, mut image: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Image::ImageDyn>>>) {
        if crate::java::lang::JavaSelf::java_is_null(&(image)) {
            return;
        }
        if jcall!(image).isMutable() {
            let mut mutableImage: Option<Rc<RefCell<SwtMutableImage>>> = (image).clone().map(|reference| { assert!({ #[cfg(allbinary_desktop)] let java_borrowed = unsafe { &*reference.as_ptr() }; #[cfg(not(allbinary_desktop))] let java_borrowed = reference.borrow(); let java_any: &dyn std::any::Any = &*java_borrowed; java_any.is::<SwtMutableImage>() }, "ClassCastException: not a SwtMutableImage"); unsafe { Rc::from_raw(Rc::into_raw(reference) as *const RefCell<SwtMutableImage>) } });
            { let java_arguments = ({ let erased = ({ let java_arguments = (); crate::javax::microedition::lcdui::Image::ImageDyn::getImage(jcall!(mutableImage)) }).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Resource::ResourceDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::eclipse::swt::graphics::Resource::Resource>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Resource::ResourceDyn>>) }) },); self.disposeResource(java_arguments.0) };
        } else {
        }
    }
    

    pub fn disposeResource(&mut self, mut resource: Option<Rc<RefCell<dyn crate::org::eclipse::swt::graphics::Resource::ResourceDyn>>>) {
        if !jcall!(resource).isDisposed() {
            println!("{}", ({ let java_field = jcall!(self.commonStrings).CLOSE.clone(); java_field }).clone());
            jcall!(resource).dispose();
        }
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            commonStrings: None,
        }
    }
}


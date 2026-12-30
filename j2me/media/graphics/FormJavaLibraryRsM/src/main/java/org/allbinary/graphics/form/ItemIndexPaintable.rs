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
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ItemIndexPaintable {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ItemIndexPaintable
impl crate::java::lang::JavaCycles::JavaTrace for ItemIndexPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static ItemIndexPaintable_instance: crate::JavaStatic<Option<Rc<RefCell<dyn ItemIndexPaintableDyn>>>> = crate::JavaStatic::new(|| ItemIndexPaintable::new().map(|reference| reference as Rc<RefCell<dyn ItemIndexPaintableDyn>>));

impl ItemIndexPaintable {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<dyn ItemIndexPaintableDyn>>> {
        return ItemIndexPaintable_instance.with(Clone::clone).clone();
    }
    

    // throws Exception
    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 {
        return 0;
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}
pub trait ItemIndexPaintableDyn: std::any::Any {
    fn as_ItemIndexPaintable(&self) -> &ItemIndexPaintable;
    fn as_ItemIndexPaintable_mut(&mut self) -> &mut ItemIndexPaintable;
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 { ItemIndexPaintable::paint(self.as_ItemIndexPaintable_mut(), graphics, index, item, dx, dy) }
}
impl ItemIndexPaintableDyn for ItemIndexPaintable {
    fn as_ItemIndexPaintable(&self) -> &ItemIndexPaintable { self }
    fn as_ItemIndexPaintable_mut(&mut self) -> &mut ItemIndexPaintable { self }
}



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
// package org.allbinary.graphics.form
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Graphics::Graphics;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::java::lang::Exception::*;
use super::ItemIndexPaintable::ItemIndexPaintable;
use super::MultipleScrollSelectionHorizontalForm::MultipleScrollSelectionHorizontalForm;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct MultipleScrollSelectionFormHorizontalPaintable {
    pub base: ItemIndexPaintable,
    pub multipleScrollSelectionForm: Option<Rc<RefCell<MultipleScrollSelectionHorizontalForm>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of MultipleScrollSelectionFormHorizontalPaintable
impl crate::java::lang::JavaCycles::JavaTrace for MultipleScrollSelectionFormHorizontalPaintable {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.multipleScrollSelectionForm, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.multipleScrollSelectionForm);
    }
}


impl MultipleScrollSelectionFormHorizontalPaintable {
    

    pub fn new_struct(mut multipleScrollSelectionForm: Option<Rc<RefCell<MultipleScrollSelectionHorizontalForm>>>) -> Self {
        let mut this = Self {
            base: ItemIndexPaintable::new_struct(),
            multipleScrollSelectionForm: None,
        };
        this.multipleScrollSelectionForm = multipleScrollSelectionForm.clone();
        this
    }

    pub fn new(mut multipleScrollSelectionForm: Option<Rc<RefCell<MultipleScrollSelectionHorizontalForm>>>) -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(multipleScrollSelectionForm)))))
    }
    

    // throws Exception
    pub fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 {
        return jcall!(self.multipleScrollSelectionForm).paintHorizontal(graphics.clone(), index.clone(), item.clone(), dx.clone(), dy.clone());
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " MultipleScrollSelectionFormHorizontalPaintable ItemIndexPaintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " MultipleScrollSelectionFormHorizontalPaintable ItemIndexPaintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ItemIndexPaintable::default_struct(),
            multipleScrollSelectionForm: None,
        }
    }
}
impl std::ops::Deref for MultipleScrollSelectionFormHorizontalPaintable {
    type Target = ItemIndexPaintable;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for MultipleScrollSelectionFormHorizontalPaintable {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintableDyn for MultipleScrollSelectionFormHorizontalPaintable {
    fn as_ItemIndexPaintable(&self) -> &crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintable { &self.base }
    fn as_ItemIndexPaintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ItemIndexPaintable::ItemIndexPaintable { &mut self.base }
    fn paint(&mut self, mut graphics: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>, mut index: i32, mut item: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>, mut dx: i32, mut dy: i32) -> i32 { Self::paint(self, graphics, index, item, dx, dy) }
}



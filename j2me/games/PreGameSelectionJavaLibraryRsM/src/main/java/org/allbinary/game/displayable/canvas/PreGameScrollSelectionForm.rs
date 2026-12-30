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
// package org.allbinary.game.displayable.canvas
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItem;
use crate::org::allbinary::graphics::Rectangle::Rectangle;
use crate::org::allbinary::graphics::color::BasicColor::BasicColor;
use crate::org::allbinary::graphics::form::FormTypeFactory::FormTypeFactory;
use crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactory;
use crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct PreGameScrollSelectionForm {
    pub base: ScrollCurrentSelectionForm,
}


impl PreGameScrollSelectionForm {
    

    pub fn new_struct(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Self {
        let mut java_value = Self::default_struct();
        java_value.init_struct(title, items, formPaintableFactory, backgroundBasicColor, foregroundBasicColor);
        java_value
    }

    // The Java constructor on the object (two-phase construction: this is registered)
    pub fn init_struct(&mut self, mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) {
        let this: &mut Self = self;
    this.base.init_struct(title.clone(), items.clone(), formPaintableFactory.clone(), 0, 3, false, backgroundBasicColor.clone(), foregroundBasicColor.clone());
        // super(...) is in the struct literal above
    }

    pub fn new(mut title: String, mut items: Vec<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>>, mut formPaintableFactory: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::ItemPaintableFactory::ItemPaintableFactoryDyn>>>, mut backgroundBasicColor: Option<Rc<RefCell<BasicColor>>>, mut foregroundBasicColor: Option<Rc<RefCell<BasicColor>>>) -> Option<Rc<RefCell<Self>>> {
        let this = Self::java_self_new(Some(Rc::new(RefCell::new(Self::default_struct()))));
        unsafe { &mut *this.as_ref().expect("new object").as_ptr() }.init_struct(title, items, formPaintableFactory, backgroundBasicColor, foregroundBasicColor);
        this
    }
    

    // throws Exception
    pub fn init(&mut self, mut rectangle: Option<Rc<RefCell<Rectangle>>>) {
        { let java_arguments = (rectangle.clone(), ({ let java_field = jcall!(FormTypeFactory::getInstance()).TEMP_HORIZONTAL_FORM.clone(); java_field }).clone(),); self.base.init(java_arguments.0, java_arguments.1) };
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomForm::CustomFormDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base.base.base), crate::java::lang::JavaSelf::java_self_address(value), " PreGameScrollSelectionForm ScrollCurrentSelectionForm ScrollSelectionForm PaintableForm ABCustomForm CustomForm CustomScreen CustomDisplayable Paintable ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base.base.base.base.base.base.base.base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::graphics::paint::Paintable::PaintableDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            base: ScrollCurrentSelectionForm::default_struct(),
        }
    }
}
impl std::ops::Deref for PreGameScrollSelectionForm {
    type Target = ScrollCurrentSelectionForm;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for PreGameScrollSelectionForm {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn for PreGameScrollSelectionForm {
    fn as_PaintableForm(&self) -> &crate::org::allbinary::graphics::form::PaintableForm::PaintableForm { &self.base.base.base }
    fn as_PaintableForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::PaintableForm::PaintableForm { &mut self.base.base.base }
    fn init(&mut self, p1: Option<Rc<RefCell<crate::org::allbinary::graphics::Rectangle::Rectangle>>>, p2: Option<Rc<RefCell<crate::org::allbinary::graphics::form::FormType::FormType>>>) { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::init(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self), p1, p2) }
}
impl crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn for PreGameScrollSelectionForm {
    fn as_ScrollCurrentSelectionForm(&self) -> &crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm { &self.base }
    fn as_ScrollCurrentSelectionForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm { &mut self.base }
}
impl crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn for PreGameScrollSelectionForm {
    fn as_ScrollSelectionForm(&self) -> &crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm { &self.base.base }
    fn as_ScrollSelectionForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm { &mut self.base.base }
    fn getDiffX(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::getDiffX(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self), p1) }
    fn getDx(&mut self) -> i32 { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::getDx(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self)) }
    fn getDy(&mut self) -> i32 { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::getDy(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self)) }
}
impl crate::org::allbinary::graphics::form::ABCustomForm::ABCustomFormDyn for PreGameScrollSelectionForm {
    fn as_ABCustomForm(&self) -> &crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &self.base.base.base.base }
    fn as_ABCustomForm_mut(&mut self) -> &mut crate::org::allbinary::graphics::form::ABCustomForm::ABCustomForm { &mut self.base.base.base.base }
}
impl crate::org::allbinary::graphics::paint::Paintable::PaintableDyn for PreGameScrollSelectionForm {
    fn as_Paintable(&self) -> &crate::org::allbinary::graphics::paint::Paintable::Paintable { &self.base.base.base.base.base.base.base.base }
    fn as_Paintable_mut(&mut self) -> &mut crate::org::allbinary::graphics::paint::Paintable::Paintable { &mut self.base.base.base.base.base.base.base.base }
}
impl crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayableDyn for PreGameScrollSelectionForm {
    fn as_CustomDisplayable(&self) -> &crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &self.base.base.base.base.base.base.base }
    fn as_CustomDisplayable_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomDisplayable::CustomDisplayable { &mut self.base.base.base.base.base.base.base }
    fn getWidth(&mut self) -> i32 { crate::org::allbinary::graphics::form::PaintableForm::PaintableForm::getWidth(crate::org::allbinary::graphics::form::PaintableForm::PaintableFormDyn::as_PaintableForm_mut(self)) }
    fn hideNotify(&mut self) { crate::org::microemu::graphics::form::CustomForm::CustomForm::hideNotify(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self)) }
    fn keyPressed(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomForm::CustomForm::keyPressed(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
    fn keyRepeated(&mut self, p1: i32) { crate::org::microemu::graphics::form::CustomScreen::CustomScreen::keyRepeated(crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn::as_CustomScreen_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::CustomForm::CustomFormDyn for PreGameScrollSelectionForm {
    fn as_CustomForm(&self) -> &crate::org::microemu::graphics::form::CustomForm::CustomForm { &self.base.base.base.base.base }
    fn as_CustomForm_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomForm::CustomForm { &mut self.base.base.base.base.base }
    fn append(&mut self, p1: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::form::item::ABCustomItem::ABCustomItemDyn>>>) -> i32 { crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionForm::append(crate::org::allbinary::graphics::form::ScrollSelectionForm::ScrollSelectionFormDyn::as_ScrollSelectionForm_mut(self), p1) }
}
impl crate::org::microemu::graphics::form::CustomScreen::CustomScreenDyn for PreGameScrollSelectionForm {
    fn as_CustomScreen(&self) -> &crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &self.base.base.base.base.base.base }
    fn as_CustomScreen_mut(&mut self) -> &mut crate::org::microemu::graphics::form::CustomScreen::CustomScreen { &mut self.base.base.base.base.base.base }
    fn traverse(&mut self, p1: i32, p2: i32, p3: i32) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::traverse(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1, p2, p3) }
    fn paintContent(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) -> i32 { crate::org::microemu::graphics::form::CustomForm::CustomForm::paintContent(crate::org::microemu::graphics::form::CustomForm::CustomFormDyn::as_CustomForm_mut(self), p1) }
}
impl crate::org::allbinary::graphics::paint::PaintableInterface::PaintableInterface for PreGameScrollSelectionForm {
    fn paint(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::paint(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self), p1) }
    fn paintThreed(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::paint::Paintable::Paintable::paintThreed(crate::org::allbinary::graphics::paint::Paintable::PaintableDyn::as_Paintable_mut(self), p1) }
}
impl crate::org::allbinary::graphics::font::UpdateMyFontInterface::UpdateMyFontInterface for PreGameScrollSelectionForm {
    fn updateMeasurement(&mut self, p1: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Graphics::GraphicsDyn>>>) { crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionForm::updateMeasurement(crate::org::allbinary::graphics::form::ScrollCurrentSelectionForm::ScrollCurrentSelectionFormDyn::as_ScrollCurrentSelectionForm_mut(self), p1) }
}


